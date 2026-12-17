//! Independent endpoint and integer controls for point exclusion.
use super::{q, sample};
use crate::{
    affine,
    exclusion::{Proof, System},
    Int, Nat, Rational as Q, Result,
};
use serde_json::{json, Value};

pub fn absence() -> Result<Value> {
    let seeds = [q(0)];
    let actions = [(q(1) / q(3), q(0)), (q(1) / q(3), q(2) / q(3))];
    let sys = System::new(&seeds, &actions)?;
    // After six middle-third removals each surviving closed interval
    // has width one grid unit. Its left endpoint is a finite word from
    // zero. The right endpoint requires an infinite tail of twos.
    let mut left = vec![0i32];
    let mut scale = 1;
    for _ in 0..6 {
        left = left.iter().flat_map(|x| [3 * x, 3 * x + 2]).collect();
        scale *= 3;
    }
    let (mut hits, mut limits, mut separated) = (0, 0, 0);
    for i in 0..=scale {
        let t = q(i) / q(scale);
        let p = sys.discover(&t, 16)?.ok_or("unfinished grid search")?;
        if !sys.verify(&t, &p) {
            return Err(format!("invalid proof at {t}"));
        }
        let distance = left.iter().map(|&x| (x - i).max(i - x - 1)).min().unwrap();
        match p {
            Proof::Hit { .. } if left.contains(&i) => hits += 1,
            Proof::Limit { .. } if left.contains(&(i - 1)) => limits += 1,
            Proof::Separated { bounds, .. } if bounds[0] <= q(distance) / q(scale) => {
                separated += 1
            }
            _ => return Err(format!("endpoint control disagrees at {t}")),
        }
    }

    // Before depth n all nonzero values are at least 2/3^(n-1).
    let depth = 1024;
    let late = Q::new(2.into(), Int::from(3).pow(depth));
    let proof = sys
        .discover(&late, depth as usize + 1)?
        .ok_or("missing late hit")?;
    let Proof::Hit { word, .. } = &proof else {
        return Err("excluded late hit".into());
    };
    if word.len() != depth as usize
        || !sys.verify(&late, &proof)
        || sys.discover(&late, 32)?.is_some()
    {
        return Err("wrong late witness or premature conclusion".into());
    }
    // Each image has width 2/3. Together they cover [0,1], but a
    // finite word has denominator dividing a power of three.
    let overlap = [(q(2) / q(3), q(0)), (q(2) / q(3), q(1) / q(3))];
    let dense = System::new(&seeds, &overlap)?;
    let half = q(1) / q(2);
    let p = dense.discover(&half, 1)?.ok_or("unfinished cover")?;
    if !dense.verify(&half, &p) {
        return Err("missed denominator obstruction".into());
    }
    // Now 2 is allowed. Either predecessor of 1/2 needs a factor 3.
    let other = [(q(3) / q(4), q(0)), (q(3) / q(4), q(1) / q(4))];
    let changed = System::new(&seeds, &other)?;
    let next = changed
        .discover(&half, 1)?
        .ok_or("unfinished predecessor proof")?;
    let (
        Proof::Dense { divisor: first, .. },
        Proof::Dense {
            divisor: second, ..
        },
    ) = (&p, &next)
    else {
        return Err("missing arithmetic certificates".into());
    };
    if changed.verify(&half, &p) || !changed.verify(&half, &next) {
        return Err("failed to replace the invalid divisor".into());
    }
    let unresolved = [overlap[0].clone(), overlap[1].clone(), (q(0), q(1) / q(6))];
    let open = System::new(&seeds, &unresolved)?;
    if open.verify(&half, &p) || open.discover(&half, 64)?.is_some() {
        return Err("expected unresolved inverse search".into());
    }

    // On the common integer domain compare equality to two thresholds.
    // Time only after checking both against direct ternary expansion.
    let nat_seeds = [Nat::default()];
    let nat_actions = [(3u8.into(), 0u8.into()), (3u8.into(), 2u8.into())];
    let grow = [(q(3), q(0)), (q(3), q(2))];
    let integer = System::new(&seeds, &grow)?;
    let thresholds: Vec<[Nat; 2]> = (0u32..=729).map(|t| [t.into(), (t + 1).into()]).collect();
    let targets: Vec<_> = (0..=729).map(q).collect();
    let prior = || {
        thresholds
            .iter()
            .map(|cuts| {
                let model = affine::discover(&nat_seeds, &nat_actions, cuts, 64)?
                    .ok_or("unfinished partition")?;
                Ok(model.machine.out.iter().any(|row| row == &[false, true]))
            })
            .collect::<Result<Vec<_>>>()
    };
    let discover = || {
        targets
            .iter()
            .map(|t| {
                integer
                    .discover(t, 64)?
                    .ok_or_else(|| "unfinished integer search".to_string())
            })
            .collect::<Result<Vec<_>>>()
    };
    for (i, (was_hit, p)) in prior()?.into_iter().zip(discover()?).enumerate() {
        let expected = !Nat::from(i).to_str_radix(3).contains('1');
        if was_hit != expected
            || matches!(p, Proof::Hit { .. }) != expected
            || !integer.verify(&targets[i], &p)
        {
            return Err(format!("integer disagreement at {i}"));
        }
    }
    Ok(json!({
        "grid":{"denominator":scale,"hit":hits,"limit":limits,"separated":separated},
        "without_target":unnamed()?,
        "first_hit":word.len(),
        "late_budget_32":"unknown",
        "forbidden_divisors":{"two_thirds":first.to_string(),"three_quarters":second.to_string()},
        "reset_budget_64":"unknown",
        "integer":{"targets":targets.len(),"affine":sample(2,prior)?,"exclusion":sample(2,discover)?}
    }))
}

// No event or modulus goes into discovery. For this system, reducing
// modulo 81 keeps the last four digits, each independently 0 or 1.
// On 0..81 these residues coincide with the reachable integers.
fn unnamed() -> Result<Value> {
    let seeds = [q(0)];
    let actions = [(q(3), q(0)), (q(3), q(1))];
    let system = System::new(&seeds, &actions)?;
    let search = || system.exclusions(4096);
    let classes = search()?;
    if !classes.iter().all(|c| system.verify_residues(c)) {
        return Err("invalid residue proof".into());
    }
    let digits = classes
        .iter()
        .find(|c| c.modulus == 81)
        .ok_or("missed four-digit exclusions")?;
    let targets: Vec<_> = (0..81).map(q).collect();
    let individual = || {
        targets
            .iter()
            .map(|t| {
                system
                    .discover(t, 64)?
                    .ok_or_else(|| "incomplete point search".to_string())
            })
            .collect::<Result<Vec<_>>>()
    };
    for (i, p) in individual()?.iter().enumerate() {
        let missing = Nat::from(i).to_str_radix(3).contains('2');
        if digits.excluded.contains(&i) != missing
            || matches!(p, Proof::Hit { .. }) == missing
            || !system.verify(&targets[i], p)
        {
            return Err(format!("disagreement at {i}"));
        }
    }

    // One new permitted action invalidates the old certificate.
    let modified = [(q(3), q(0)), (q(3), q(1)), (q(0), q(2))];
    let reset = System::new(&seeds, &modified)?;
    let hit = reset.discover(&q(64), 64)?.ok_or("missing reset witness")?;
    let Proof::Hit { word, .. } = &hit else {
        return Err("excluded possible value".into());
    };
    if reset.verify_residues(digits)
        || !reset.verify(&q(64), &hit)
        || reset
            .exclusions(4096)?
            .iter()
            .any(|c| c.excluded.contains(&(64 % c.modulus)))
    {
        return Err("failed reset control".into());
    }
    Ok(json!({
        "moduli":classes.iter().map(|c|c.modulus).collect::<Vec<_>>(),
        "reachable_mod_81":digits.reachable,
        "excluded_mod_81":digits.excluded.len(),
        "reset_word":word,
        "individual":sample(10,individual)?,
        "discovery":sample(10,search)?
    }))
}
