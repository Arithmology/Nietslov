//! Vary one resource at a time without changing the mathematical question.
use crate::{
    goal::{discover_with_resources as solve, Answer, Resources},
    Result,
};
use serde_json::{json, Value};
use std::num::NonZeroUsize;

const AXES: &str = "Space a,b,c,d in 0..11; maximum 1728*a+144*b+12*c+d";
const CUBES: &str = "Model natural a,b,c,d; a>0; b>0; c>0; a^3+b^3+c^3=d^3; minimum d";
const DRAW: &str =
    "Space draw a,b,c,d,e,f,g,h,j from 1..9; let t=a+b+c; where d+e+f=t & g+h+j=t; count";

pub fn study() -> Result<Value> {
    // All four base-12 digits can independently reach their upper endpoint.
    let baseline = solve(AXES, Resources::default());
    let work = (1..=4).map(|k| 12usize.pow(k)).sum();
    let limits = Resources::with_work(work);
    let below = solve(AXES, Resources::with_work(work - 1));
    let full = solve(AXES, limits);
    let c = full.certificate.as_ref().ok_or("missing maximum")?;
    let maximum = 12usize.pow(4) - 1;
    if [&baseline, &below]
        .iter()
        .any(|d| d.reason.as_deref() != Some("budget exhausted") || d.certificate.is_some())
        || full.work != work
        || !matches!(&c.answer, Answer::Value {value} if value == &maximum.to_string())
        || !c.verify_with_resources(limits)?
    {
        return Err("work boundary disagrees with prefix count".into());
    }

    // Independent enumeration through the first attainable cube.
    let cube = |x: usize| x.pow(3);
    let minimum = (1..=10)
        .find(|&d| {
            (1..d).any(|a| (1..d).any(|b| (1..d).any(|c| cube(a) + cube(b) + cube(c) == cube(d))))
        })
        .ok_or("no control minimum")?;
    let measured = solve(CUBES, limits);
    let bytes = measured.resources.unwrap().peak_table_bytes;
    let exact = Resources {
        table_bytes: bytes,
        ..limits
    };
    let short = solve(
        CUBES,
        Resources {
            table_bytes: bytes.checked_sub(1).ok_or("missing index")?,
            ..limits
        },
    );
    let fit = solve(CUBES, exact);
    let c = fit.certificate.as_ref().ok_or("missing minimum")?;
    if short.reason.as_deref() != Some("table budget exhausted")
        || short.certificate.is_some()
        || !matches!(&c.answer,Answer::Extremum {value,..} if value == &minimum.to_string())
        || !c.verify_with_resources(exact)?
    {
        return Err("index boundary disagrees with direct enumeration".into());
    }

    // Choose the positions of two ordered triples. The third is forced.
    let mut count = 0;
    for a in 0..512u32 {
        let eligible = |s: u32| {
            s.count_ones() == 3 && (1..=9).filter(|i| s & (1 << (i - 1)) != 0).sum::<u32>() == 15
        };
        if eligible(a) {
            count += (0..512).filter(|&b| a & b == 0 && eligible(b)).count() * 6usize.pow(3);
        }
    }
    let draw = |n| {
        solve(
            DRAW,
            Resources {
                workers: NonZeroUsize::new(n),
                ..limits
            },
        )
    };
    let serial = draw(1);
    let parallel = draw(2);
    for d in [&serial, &parallel] {
        let c = d.certificate.as_ref().ok_or("missing draw count")?;
        if !matches!(&c.answer,Answer::Count {count:n} if n == &count.to_string())
            || serial.work != parallel.work
            || !c.verify_with_resources(limits)?
        {
            return Err("worker counts disagree with positional control".into());
        }
    }
    Ok(json!({
        "work":{"maximum":maximum,"baseline":baseline,"one_less":below,"at_limit":full},
        "table_bytes":{"minimum":minimum,"one_less":short,"at_limit":fit},
        "workers":{"count":count,"one":serial,"up_to_two":parallel}
    }))
}
