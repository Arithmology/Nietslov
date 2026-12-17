//! When does the span of closed observations admit an impossible reading?
use super::{q, reconstruct};
use crate::{
    finite, grid, linear,
    relation::{join, Decoder, Key::Site, Row, Tables},
    Nat, Result,
};
use num_traits::{One, ToPrimitive};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub(super) const N: usize = 4;

pub(super) fn systems() -> impl Iterator<Item = (Vec<usize>, Tables)> {
    (0..N.pow(N as u32)).map(|code| {
        let next: Vec<_> = (0..N).map(|i| (code / N.pow(i as u32)) % N).collect();
        let mut laws = vec![];
        for (i, &j) in next.iter().enumerate() {
            laws.push(
                [(0, 0), (0, 1), (1, 1)]
                    .into_iter()
                    .filter(|(a, b)| i != j || a == b)
                    .map(|(a, b)| Row::from([(Site(i), q(a)), (Site(j), q(b))]))
                    .collect(),
            );
        }
        (next, laws)
    })
}

pub fn implications() -> Result<Value> {
    let (mut total, mut impossible, mut exact, mut constrained) = (0, 0, 0, 0);
    let mut maps = 0;
    for (next, laws) in systems() {
        let transitions: Vec<_> = next.iter().map(|&i| vec![i]).collect();
        let mut expr = json!(0);
        for (i, &j) in next.iter().enumerate() {
            expr = json!(["-", expr, ["*", format!("x{i}"), ["-", 1, format!("x{j}")]]]);
        }
        let mut plain = Decoder::new(N, vec![])?;
        let mut guarded = Decoder::new(N, laws.clone())?;
        let mut packed = vec![];
        for seed in 0..N {
            let seen = finite::reachable(&transitions, &[seed], None)?.states;
            let x: Vec<_> = (0..N).map(|i| q(i32::from(seen.contains(&i)))).collect();
            plain.observe(&x)?;
            if guarded.observe(&x)?.is_some() {
                return Err("rejected a closed reading".into());
            }
            packed.push(seen.iter().map(|i| Nat::one() << *i).sum::<Nat>());
        }
        let rank = N - finite::cycles(&next)?
            .iter()
            .map(|c| c.len() - 1)
            .sum::<usize>();
        if rank != plain.ports().len() || linear::binary_span(packed).len() != rank {
            return Err("inconsistent ranks".into());
        }
        let mut joined = BTreeSet::new();
        for row in join(N, laws)? {
            joined.insert((0..N).map(|i| row[&Site(i)].clone()).collect::<Vec<_>>());
        }
        let graph = grid::index(&vec![Nat::one(); N], &expr, None, None, false)?
            .graph
            .ok_or("incomplete graph")?;
        let mut addressed = BTreeSet::new();
        for i in 0..graph.count().to_usize().ok_or("invalid count")? {
            let p = graph.point(&Nat::from(i))?;
            addressed.insert(
                p.into_iter()
                    .map(|v| crate::Rational::from_integer(v.into()))
                    .collect::<Vec<_>>(),
            );
        }
        let mut extra = 0;
        let mut legal = 0;
        for bits in 0usize..(1 << N) {
            let x: Vec<_> = (0..N).map(|i| q(((bits >> i) & 1) as i32)).collect();
            let expected = next.iter().enumerate().all(|(i, &j)| x[i] <= x[j]);
            let predicted = reconstruct(&plain, &x)? == x;
            let allowed = guarded.observe(&x)?.is_none();
            if (expected && !predicted)
                || allowed != expected
                || addressed.contains(&x) != expected
                || joined.contains(&x) != expected
            {
                return Err(format!("disagreement for {next:?}"));
            }
            extra += usize::from(predicted && !expected);
            legal += usize::from(expected);
        }
        if plain.ports() != guarded.ports() || Nat::from(legal) != *graph.count() {
            return Err("inconsistent graph or projection".into());
        }
        total += legal;
        exact += usize::from(extra == 0);
        impossible += extra;
        constrained += 1;
        maps += 1;
    }
    Ok(
        json!({"maps":maps,"readings":maps*(1<<N),"admissible":total,"linear_exact_maps":exact,
             "linear_false_positives":impossible,"constrained_exact_maps":constrained}),
    )
}
