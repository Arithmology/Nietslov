//! No markers, observation functions, proposed identities or action matches.
use super::sample;
use crate::{
    transfer::{audit, discover, Inspection, System, Verdict},
    Result,
};
use serde_json::{json, Value};

const BUDGET: usize = 1 << 20;

pub(super) fn cycle(n: usize, steps: &[usize]) -> System {
    (0..n)
        .map(|x| steps.iter().map(|a| (x + a) % n).collect())
        .collect()
}

fn checked(tables: &[System]) -> Result<Inspection> {
    let result = audit(tables, BUDGET)?;
    if !result.finished || result.audits.len() != tables.len().pow(2) {
        return Err("incomplete audit".into());
    }
    for a in &result.audits {
        if a.check(tables, BUDGET)? != Some(true) {
            return Err("failed audit replay".into());
        }
    }
    Ok(result)
}

// For one unit step on each cycle, all reference word substitutions
// agree on a pair iff its length difference is divisible by the period.
fn periods() -> Result<usize> {
    let mut obstructions = 0;
    for p in 1..=12 {
        for q in 1..=12 {
            let r = checked(&[cycle(p, &[1]), cycle(q, &[1])])?;
            for a in &r.audits {
                let periods = [p, q];
                let blocked = matches!(a.verdict, Verdict::Obstruction(_));
                if blocked != (periods[a.reference] % periods[a.target] != 0) {
                    return Err("audit disagrees with period divisibility".into());
                }
                if (a.reference, a.target) == (0, 1) && blocked {
                    obstructions += 1;
                }
            }
        }
    }
    Ok(obstructions)
}

pub fn blindspots() -> Result<Value> {
    // Revisit exactly the pair whose three measured levels transfer
    // both ways. Test whether the omitted motion can transfer as well.
    let original = super::transfer::examples();
    let systems = &original[..2];
    let links = discover(systems, BUDGET)?;
    let hidden = checked(systems)?;
    if !links.finished
        || links.links.len() != 2
        || links
            .links
            .iter()
            .any(|l| l.forward.is_none() || l.backward.is_none())
    {
        return Err("lost the original two-way transfers".into());
    }
    for a in &hidden.audits {
        if a.target == a.reference {
            continue;
        }
        let Verdict::Obstruction(w) = &a.verdict else {
            return Err("missed hidden motion".into());
        };
        let (letter, power) = if a.reference == 0 { (0, 4) } else { (1, 5) };
        if w.words != [vec![letter; 2], vec![letter; power]] {
            return Err("unexpected identity on the original tables".into());
        }
    }
    let pair = |moves: &[usize]| [cycle(5, moves), cycle(10, moves)];
    let before = pair(&[4, 8]);
    let after = pair(&[4, 8, 1]);
    let mut cases = vec![];
    for systems in [&before, &after] {
        let previous = discover(systems, BUDGET)?;
        let result = checked(systems)?;
        if !previous.finished
            || !previous.links.is_empty()
            || result.classes.iter().flatten().any(|&x| x != 0)
        {
            return Err("an absolute position became observable".into());
        }
        for a in &result.audits {
            let expanded = systems[0][0].len() == 3;
            match &a.verdict {
                Verdict::Recovered(m) if a.reference == a.target => {
                    let size = if expanded && a.target == 1 { 10 } else { 5 };
                    if a.probes.len() != 1 || m.out.len() != size {
                        return Err("incorrect recovered action effects".into());
                    }
                }
                Verdict::Obstruction(w) if expanded && (a.target, a.reference) == (1, 0) => {
                    // This is a control on the returned equation only.
                    if w.words != [vec![], vec![2; 5]] {
                        return Err("unexpected cycle law".into());
                    }
                }
                Verdict::Recovered(_) if !expanded || a.target == 0 => (),
                _ => return Err("wrong direction of the cycle obstruction".into()),
            }
        }
        cases.push(json!({"systems":systems,"transfer":previous,"inspection":result}));
    }

    // Same size and same number of effects. A transposition and a
    // rotation on the six permutations of three objects do not commute.
    let permutations = [
        cycle(6, &[1]),
        vec![
            vec![2, 3],
            vec![4, 5],
            vec![0, 1],
            vec![5, 4],
            vec![1, 0],
            vec![3, 2],
        ],
    ];
    let order = checked(&permutations)?;
    let Verdict::Obstruction(w) = &order.audits[2].verdict else {
        return Err("missed order".into());
    };
    if w.words != [vec![0, 1], vec![1, 0]] {
        return Err("unexpected order test".into());
    }

    // Each button is idempotent. Only a composition can expose the swap.
    let composed = [
        vec![vec![2, 0], vec![3, 1], vec![2, 1], vec![3, 0]],
        cycle(2, &[1]),
    ];
    let swap = checked(&composed)?;
    if !matches!(swap.audits[2].verdict, Verdict::Recovered(_))
        || !swap.audits[2].probes.iter().any(|p| p.images[0].len() > 1)
    {
        return Err("lost composite probe".into());
    }
    let replay = checked(&after)?;
    let timing = json!({
        "transfer":sample(100,||discover(&after,BUDGET))?,
        "audit":sample(100,||audit(&after,BUDGET))?,
        "check_obstruction":sample(100,||replay.audits[2].check(&after,BUDGET))?,
    });
    Ok(
        json!({"original":{"systems":systems,"transfer":links,"inspection":hidden},
        "cycles":cases,"period_pairs":144,"period_obstructions":periods()?,
        "order":{"systems":permutations,"inspection":order},
        "composed":{"systems":composed,"inspection":swap},"timing":timing}),
    )
}
