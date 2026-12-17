//! Hide the transitions from the learner. Compare passive readings, labeled
//! singleton probes and a fresh model choosing all its own probes.
use super::{
    implications::{systems, N},
    q, reconstruct, sample,
};
use crate::{
    closure::{Explorer, Probe, Reading},
    finite,
    relation::Decoder,
    Result,
};
use serde_json::{json, Value};

const SIZE: usize = 1 << N;

pub fn exploration() -> Result<Value> {
    let rows: Vec<Vec<_>> = (0..SIZE)
        .map(|x| (0..N).map(|i| q(((x >> i) & 1) as i32)).collect())
        .collect();
    let mut prepared = Vec::new();
    let (mut linear_extra, mut excluded, mut forced, mut open) = (0, 0, 0, 0);
    let (mut paired, mut passive_open) = (0, 0);
    let mut histogram = [0usize; SIZE + 1];

    for (next, laws) in systems() {
        let graph: Vec<_> = next.iter().map(|&j| vec![j]).collect();
        let probe = |seed: u64| -> Result<u64> {
            let starts: Vec<_> = (0..N).filter(|i| seed & (1 << i) != 0).collect();
            Ok(finite::reachable(&graph, &starts, None)?
                .states
                .iter()
                .fold(0, |x, i| x | (1 << i)))
        };
        let mut active = Explorer::new(N)?;
        let mut asked = [false; SIZE];
        loop {
            match active.next_probe(4096) {
                Probe::Ask(seed) => {
                    if std::mem::replace(&mut asked[seed as usize], true) {
                        return Err("repeated a settled probe".into());
                    }
                    active.observe(seed, probe(seed)?)?;
                }
                Probe::Complete => break,
                Probe::Exhausted => return Err(format!("probe budget exhausted for {next:?}")),
            }
        }
        histogram[asked.iter().filter(|&&b| b).count()] += 1;

        // Independent control from the original definition of a legal reading.
        let legal: Vec<u64> = (0..SIZE as u64)
            .filter(|x| {
                next.iter()
                    .enumerate()
                    .all(|(i, j)| x & (1 << i) == 0 || x & (1 << j) != 0)
            })
            .collect();
        let mut passive = Explorer::new(N)?;
        let mut labeled = Explorer::new(N)?;
        let mut plain = Decoder::new(N, vec![])?;
        let mut supplied = Decoder::new(N, laws)?;
        let mut seen = [false; SIZE];
        for i in 0..N {
            let seed = 1 << i;
            let response = probe(seed)?;
            seen[response as usize] = true;
            passive.observe(response, response)?;
            labeled.observe(seed, response)?;
            // After just two probes, can we distinguish two unseen
            // readings with the same number of active sites?
            if i == 1 {
                let (mut yes, mut no) = (false, false);
                for x in (0..SIZE as u64).filter(|x| x.count_ones() == 2 && !seen[*x as usize]) {
                    match labeled.bounds(x)?.reading {
                        Reading::Forced if legal.contains(&x) => yes = true,
                        Reading::Excluded if !legal.contains(&x) => no = true,
                        Reading::Undetermined => (),
                        _ => return Err(format!("wrong unseen verdict for {next:?}, reading {x}")),
                    }
                }
                paired += usize::from(yes && no);
            }
            plain.observe(&rows[response as usize])?;
            if supplied.observe(&rows[response as usize])?.is_some() {
                return Err("supplied laws rejected a settled reading".into());
            }
        }

        for (i, row) in rows.iter().enumerate() {
            let x = i as u64;
            let expected = legal
                .iter()
                .filter(|&&y| x & !y == 0)
                .fold((SIZE - 1) as u64, |a, y| a & y);
            let valid = expected == x;
            let learned = labeled.bounds(x)?;
            let final_model = active.bounds(x)?;
            let passive_bounds = passive.bounds(x)?;
            let predicted = reconstruct(&plain, row)? == *row;
            if supplied.observe(row)?.is_none() != valid || (valid && !predicted) {
                return Err(format!("decoder disagreement for {next:?}, reading {x}"));
            }
            if passive_bounds.lower != x
                || passive_bounds.upper != learned.upper
                || learned.lower != expected
                || learned.upper & expected != expected
                || (learned.reading == Reading::Excluded) == valid
                || final_model.lower != expected
                || final_model.upper != expected
            {
                return Err(format!("closure disagreement for {next:?}, reading {x}"));
            }
            linear_extra += usize::from(predicted && !valid);
            passive_open += usize::from(passive_bounds.reading == Reading::Undetermined);
            match learned.reading {
                Reading::Excluded => excluded += 1,
                Reading::Forced => forced += 1,
                Reading::Undetermined => open += 1,
            }
        }
        prepared.push((supplied, labeled));
    }
    // Time only repeated classification on the same prepared inputs.
    let supplied = sample(1, || {
        let mut count = 0;
        for (model, _) in &mut prepared {
            for row in &rows {
                count += usize::from(model.observe(row)?.is_some());
            }
        }
        Ok(count)
    })?;
    let learned = sample(100, || {
        let mut count = 0;
        for (_, model) in &prepared {
            for seed in 0..SIZE as u64 {
                count += usize::from(model.bounds(seed)?.reading == Reading::Excluded);
            }
        }
        Ok(count)
    })?;
    let probes: usize = histogram.iter().enumerate().map(|(i, n)| i * n).sum();
    Ok(json!({
        "maps":prepared.len(),"readings":prepared.len()*SIZE,"linear_false_positives":linear_extra,
        "passive_undetermined":passive_open,"maps_with_unseen_pair_after_two_probes":paired,
        "singleton_probes":{"excluded":excluded,"forced":forced,"undetermined":open},
        "active":{"probes":probes,"maps_by_probe_count":histogram,"inferred":prepared.len()*SIZE-probes},
        "prepared_batch":{"supplied_decoder":supplied,"learned_bounds":learned}
    }))
}
