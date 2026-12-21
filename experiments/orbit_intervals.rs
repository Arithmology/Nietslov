//! Count polynomially constrained bracelets, with repeated labels allowed.
use crate::{
    goal::{discover_with_resources as solve, Answer, Resources},
    Result,
};
use serde_json::{json, Value};
#[path = "bracelet.rs"]
pub(super) mod bracelet;
use bracelet::{alternate, control, question};

pub fn study() -> Result<Value> {
    let limits = Resources::with_work(4096);
    let mut cases = Vec::new();
    for (n, r, k) in [
        (10, 1, 1),
        (12, 4, 2),
        (13, 7, 1),
        (14, 24, 2),
        (15, 89, 1),
        (16, 7, 2),
    ] {
        let problem = question(n, r, k);
        let result = solve(&problem, limits);
        let (expected, ties) = control(n, r, k);
        let proof = result.certificate.as_ref().ok_or("missing orbit count")?;
        if !matches!(&proof.answer,Answer::Count{count} if count==&expected.to_string())
            || !proof.verify_with_resources(limits)?
        {
            return Err("orbit count disagrees with enumeration".into());
        }
        // Below the scan cost a cheaper independent proof may still
        // succeed. Require that proof to replay at its actual allowance.
        let reduced = Resources::with_work(result.work - 1);
        let short = solve(&problem, reduced);
        if let Some(c) = &short.certificate {
            if c.answer != proof.answer || !c.verify_with_resources(reduced)? {
                return Err("invalid lower-budget result".into());
            }
        }
        let stopped = solve(&problem, Resources::with_work(1));
        let small = solve(
            &problem,
            Resources {
                table_bytes: 0,
                ..limits
            },
        );
        if stopped.certificate.is_some()
            || (expected > 0
                && (small.certificate.is_some()
                    || small.reason.as_deref() != Some("table budget exhausted")))
            || (expected == 0
                && small.certificate.as_ref().map(|c| &c.answer) != Some(&proof.answer))
        {
            return Err("incomplete scan certified".into());
        }
        let equivalent = solve(&alternate(n, r, k), limits);
        let other = equivalent
            .certificate
            .as_ref()
            .ok_or("missing alternate count")?;
        if other.answer != proof.answer || !other.verify_with_resources(limits)? {
            return Err("equivalent presentations disagree".into());
        }
        cases.push(json!({"problem":problem,"control":expected,"tied_maximum":ties,"result":result,"alternate":equivalent,"short":short,"stopped":stopped,"small":small}));
    }
    Ok(json!({"limits":limits,"cases":cases}))
}
