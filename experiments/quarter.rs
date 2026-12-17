//! Can another prover establish both halves of a discovered limit?
use super::{q, sample};
use crate::{exclusion::System, lean, wire, Result};
use serde_json::{json, Value};
use std::time::Instant;

pub fn quarter() -> Result<Value> {
    let seeds = [q(0)];
    let actions = [(q(1) / q(3), q(0)), (q(1) / q(3), q(2) / q(3))];
    let target = q(1) / q(4);
    let system = System::new(&seeds, &actions)?;
    let search = || {
        system
            .discover(&target, 4096)?
            .ok_or_else(|| "inconclusive".into())
    };
    let baseline = search()?;
    let export = || system.certify(&target, 4096);
    let c = export()?;
    let portable = wire::certificate(&c);
    let c = wire::parse_certificate(&portable)?;
    let native = c.verify();
    if baseline != c.proof()
        || !system.verify(&target, &baseline)
        || c.seeds != seeds
        || c.updates != actions
        || c.target != target
        || !native
    {
        return Err("portable evidence differs from the original exclusion proof".into());
    }
    let start = Instant::now();
    let verified = lean::verify(&c)?;
    let elapsed = start.elapsed().as_millis();
    if !verified {
        return Err("Lean rejected the discovered limit".into());
    }

    // Break exclusion and convergence independently.
    let mut missing = c.clone();
    missing.points.pop();
    let mut reversed = c.clone();
    reversed.cycle.reverse();
    let mut controls = json!({});
    for (name, invalid) in [
        ("missing_predecessor", missing),
        ("reversed_cycle", reversed),
    ] {
        let native = invalid.verify();
        let lean = lean::verify(&invalid)?;
        if native || lean {
            return Err(format!("accepted {name}"));
        }
        controls[name] = json!({"native":native, "lean":lean});
    }
    Ok(json!({
        "certificate": portable, "toolchain": lean::TOOLCHAIN.trim(),
        "valid": {"native": native, "lean": verified},
        "controls": controls,
        "timing": {"discover": sample(100, search)?, "certify": sample(100, export)?,
                   "lean_ms": elapsed},
    }))
}
