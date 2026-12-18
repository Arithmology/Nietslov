//! Do meetings learned from short prefixes generalize to larger Collatz starts?
use super::sample;
use crate::{lean, reduction, wire, Result};
use serde_json::{json, Value};

const BRANCHES: [[u64; 2]; 2] = [[1, 0], [3, 2]];
const END: u64 = 1_000_000;
const DEPTH: usize = 24;

// Independent control, intentionally oblivious to collisions and residue tables.
fn step(x: u64) -> u64 {
    if x % 2 == 0 {
        x / 2
    } else {
        (3 * x).div_ceil(2)
    }
}

fn direct() -> Result<Vec<u64>> {
    Ok((2..=END)
        .filter(|&n| {
            let mut x = n;
            for _ in 0..DEPTH {
                x = step(x);
                if x < n {
                    return false;
                }
            }
            true
        })
        .collect())
}

// Choose a long odd ascent with a large power of three dividing the start.
// Exhaust every smaller visitor independently, including time zero.
fn obstruction() -> Result<Value> {
    let k = 5;
    let n = (1..=END)
        .find(|x| (x + 1) % (1 << k) == 0 && x % 3u64.pow(k as u32) == 0)
        .ok_or("no control start in range")?;
    let short = reduction::discover(&BRANCHES, n, k, k, reduction::DEFAULT_BUDGET)?;
    let mut x = n;
    for a in 0..=k {
        for m in 1..n {
            let mut y = m;
            for _ in 0..=a + k {
                if x == y {
                    return Err("unexpected control meeting".into());
                }
                y = step(y);
            }
        }
        x = step(x);
    }
    if short.through != n || !short.unresolved.contains(&n) {
        return Err("a bounded search closed an impossible meeting".into());
    }
    Ok(json!({"start":n,"depth":k,"extra":k,"status":"unresolved"}))
}

fn search(through: u64) -> Result<reduction::Discovery> {
    let result = reduction::discover(&BRANCHES, through, DEPTH, DEPTH, reduction::DEFAULT_BUDGET)?;
    if result.through != through {
        return Err("reduction budget exhausted".into());
    }
    Ok(result)
}

pub fn study() -> Result<Value> {
    let misses = direct()?;
    let full = search(END)?;
    let cert = full.certificate.ok_or("no reductions discovered")?;
    if cert.branches != BRANCHES || !cert.verify() || !lean::verify_reduction(&cert)? {
        return Err("reduction verification failed".into());
    }
    let mut rounds = Vec::new();
    for through in [100, 1_000, 10_000, 100_000, END] {
        let prefix;
        let c = if through == END {
            &cert
        } else {
            prefix = search(through)?
                .certificate
                .ok_or("no prefix certificate")?;
            if !cert.rules.starts_with(&prefix.rules) {
                return Err("inconsistent discovery prefix".into());
            }
            &prefix
        };
        let applied = c.apply(&misses)?;
        let mut remaining = Vec::new();
        let mut later = 0;
        for (&n, hit) in misses.iter().zip(applied) {
            if hit.is_none() {
                remaining.push(n);
            } else if n > through {
                later += 1;
            }
        }
        if through == END
            && (remaining != full.unresolved
                || full.drops != END - 1 - misses.len() as u64
                || full.reduced != (misses.len() - remaining.len()) as u64)
        {
            return Err("discovery disagrees with direct control and certificate replay".into());
        }
        rounds.push(
            json!({"through":through,"rules":c.rules.len(),"covered":misses.len()-remaining.len(),
            "later_covered":later,"later_tested":misses.iter().filter(|&&n|n>through).count()}),
        );
    }
    Ok(
        json!({"through":END,"depth":DEPTH,"extra":DEPTH,"direct_misses":misses.len(),
        "control":obstruction()?,"rounds":rounds,"unresolved":full.unresolved,"work":full.work,"certificate":wire::reduction_certificate(&cert),
        "direct":sample(1,direct)?,"discovery":sample(1,||search(END))?}),
    )
}
