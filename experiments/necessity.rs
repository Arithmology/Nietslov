//! Does a difference matter simply because no action can remove it?
use super::{blindspots::cycle, sample};
use crate::{
    transfer::{audit, necessity, Necessity, System, Verdict},
    Result,
};
use num_integer::Integer;
use serde_json::{json, Value};

const BUDGET: usize = 1 << 20;

// Check the old effect graph before interpreting any of the new results.
fn checked(t: &System) -> Result<Necessity> {
    let old = audit(std::slice::from_ref(t), BUDGET)?;
    let proof = necessity(t, BUDGET)?.ok_or("unfinished search")?;
    if !old.finished || proof.check(t, BUDGET)? != Some(true) {
        return Err("incomplete audit or failed replay".into());
    }
    let Verdict::Recovered(m) = &old.audits[0].verdict else {
        return Err("self-audit failed".into());
    };
    if m.next != proof.next {
        return Err("different action effects".into());
    }
    Ok(proof)
}

pub fn study() -> Result<Value> {
    // All differences on a circle persist. Identifying displacements
    // i and j forces exactly the residue classes modulo gcd(n, j-i).
    let mut tested = 0;
    for n in 1..=16 {
        let p = checked(&cycle(n, &[1]))?;
        for d in &p.pairs {
            let [i, j] = d.pair;
            let k = n.gcd(&(j - i));
            if d.erase.is_some()
                || d.forces_constant != (k == 1)
                || d.if_equal.iter().copied().ne((0..n).map(|x| x % k))
            {
                return Err("incorrect cyclic quotient".into());
            }
            tested += 1;
        }
    }

    // Same ten positions as the previous audit. Track the original
    // effects by running their words, even if discovery renumbers them.
    let before = cycle(10, &[4, 8]);
    let after = cycle(10, &[4, 8, 1]);
    let old = checked(&before)?;
    let new = checked(&after)?;
    let transport: Vec<_> = old
        .words
        .iter()
        .map(|w| w.iter().fold(0, |i, &a| new.next[i][a]))
        .collect();
    if old.pairs.len() != 10
        || new.pairs.len() != 45
        || new.pairs.iter().filter(|d| d.forces_constant).count() != 20
    {
        return Err("unexpected number of effects or forced differences".into());
    }
    for d in &old.pairs {
        let mut pair = d.pair.map(|i| transport[i]);
        pair.sort_unstable();
        let now = new
            .pairs
            .iter()
            .find(|x| x.pair == pair)
            .ok_or("lost old effect")?;
        if !d.forces_constant
            || d.erase.is_some()
            || now.forces_constant
            || now.erase.is_some()
            || transport
                .iter()
                .any(|&i| now.if_equal[i] != now.if_equal[0])
            || now.if_equal[new.next[0][2]] == now.if_equal[0]
        {
            return Err("the new action failed to release the earlier distinctions".into());
        }
    }

    // Reset and five independent switches give opposite answers to
    // the two questions. Fixed points generate no distinct effects.
    let reset = vec![vec![0], vec![0]];
    let switches = (0..32)
        .map(|x| [1, 2, 4, 8, 16, 31].map(|a| x ^ a).to_vec())
        .collect();
    let r = checked(&reset)?;
    let s = checked(&switches)?;
    if r.pairs.len() != 1
        || r.pairs[0].erase != Some(1)
        || !r.pairs[0].forces_constant
        || s.pairs.len() != 496
        || s.pairs
            .iter()
            .any(|d| d.erase.is_some() || d.forces_constant || d.if_equal.iter().max() != Some(&15))
        || !checked(&vec![vec![0], vec![1]])?.pairs.is_empty()
    {
        return Err("incorrect reset, switch or identity control".into());
    }
    let timing = json!({
        "blindspots":sample(100, || audit(std::slice::from_ref(&after), BUDGET))?,
        "necessity":sample(100, || necessity(&after, BUDGET))?,
        "check":sample(100, || new.check(&after, BUDGET))?,
    });
    Ok(json!({
        "cycle_pairs":tested,
        "before":{"system":before,"proof":old},
        "after":{"system":after,"proof":new},
        "transport":transport,
        "reset":{"system":reset,"proof":r},
        "switches":{"system":switches,"optional_pairs":s.pairs.len()},
        "timing":timing
    }))
}
