//! Does projecting the observable recover more than fixing the hidden state?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

fn control(q: &str, expected: Option<Vec<i64>>) -> Result<()> {
    let c = discover(q, DEFAULT_BUDGET).certificate;
    let Some(c) = c else {
        return if expected.is_none() {
            Ok(())
        } else {
            Err(format!("no result for {q}"))
        };
    };
    if !c.verify() {
        return Err(format!("invalid projection for {q}"));
    }
    let actual = match c.answer {
        Answer::Determined { value, .. } => vec![value],
        Answer::Image { values, .. } => values,
        _ => return Err("unexpected projection outcome".into()),
    };
    if Some(actual) != expected.map(|xs| xs.iter().map(i64::to_string).collect()) {
        return Err(format!("projection control mismatch for {q}"));
    }
    Ok(())
}

pub fn study() -> Result<Value> {
    let inputs = [
        "Determine x^4 given x^2=49",
        "Determine x^8+y^8 given x^2+y^2=5; x*y=2",
        "Determine (x*y)^7 given (x*y-3)^2=0",
        "Determine x^2+y^2 given x+y=7; x^2*y^2=100; x^5*y^5=100000",
        "Determine x^6+y^6 given x^2+y^2=13; x*y=6",
        "Determine (x+y)^4 given x^2+y^2=13; x*y=6",
        "Determine x^5 given (x-2)^3=0",
        "Determine (x-y)^2 given x+y=13; x*y=36",
        "Determine (x^2+2*x*y+y^2)^2 given x^2+y^2=50; x*y=25",
        "Determine (x^2+y^2)^3 given x+y=7; x*y=12",
        "Determine 2*x*y+5 given x*y=12",
        "Determine (2*u-3*v)^5 given (2*u-3*v-7)^2=0",
        "Determine u*v given u^2*v^2=25; u^3*v^3=125",
        "Determine x^2 given 9*x^2=4",
        "Determine (x-y)^6 given x+y=11; x*y=28",
        "Determine u^2+v^2 given u*v=12; (u+v)^2=49",
        "Image x+y given x^2+y^2=25; x*y=12",
        "Image x-y given x^2+y^2=25; x*y=12",
        "Image x*y given (x*y-1)*(x*y+2)=0",
        "Image a+b given a^2=4; b^2=9",
        "Image x given x^2+y^2=13; x*y=6",
        "Image x-y given x+y=7; x*y=12",
        "Image x given x*t+x=24; (x+2)*t=24",
        "Image x+y given (x+y)^2=4",
        "Image z given (z-1)^2*(z+4)^3=0",
        "Image (x+y)^2 given x^2=1; y^2=1",
        "Image x*y given x+y=11; x^2+y^2=61",
        "Image x given x*y=1; x*y=2",
        "Image x given x*y=0; x+y=3",
        "Image x given (2*x+1)*(3*x-5)=0",
        "Image pvar(a,b) given a+b=11; a*b=28",
        "Image det([[a,b],[1,1]]) given a+b=7; a*b=10",
        "Determine x given x^2=4",
        "Determine x+y given x*y=12",
        "Determine x^2 given x^2=2",
        "Determine x^2 given x^2=4; x^2=9",
        "Image x given x^2=2",
        "Image x given x*y=12",
        "Image x given (x-3)*(x^2-2)=0",
        "Image 1/x given x^2=4",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        // An image with a finite complement has no Lean export.
        let native_only =
            matches!(&d.certificate, Some(c) if matches!(c.answer, Answer::Cofinite { .. }));
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !(native_only || lean::verify_goal(c)?) {
                return Err(format!("unverified projection for {problem}"));
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"native_only":native_only,"work":d.work,"trials":d.trials,"reason":d.reason}));
    }

    // Subtracting these equations gives u+v=a+b, then uv=ab.
    // The pair is (a,b) or (b,a). Only the controls use that fact.
    let mut generated = 0;
    for a in 1i64..=8 {
        for b in 1i64..=8 {
            let k = (a + b) % 4 + 1;
            let s = a + b;
            let p = a * b;
            let givens = format!(
                "{k}*(u+v)+u*v={}; {}*(u+v)+u*v={}",
                k * s + p,
                k + 1,
                (k + 1) * s + p
            );
            control(
                &format!("Determine u^5+v^5 given {givens}"),
                Some(vec![a.pow(5) + b.pow(5)]),
            )?;
            let d = (a - b).abs();
            control(
                &format!("Image u-v given {givens}"),
                Some(if d == 0 { vec![0] } else { vec![-d, d] }),
            )?;
            control(
                &format!("Image x*y given (x*y-{a})*(x*y+{b})=0"),
                Some(vec![-b, a]),
            )?;
            control(&format!("Determine x-y given x*y={p}"), None)?;
            generated += 4;
        }
    }
    let batch = || {
        Ok(inputs
            .iter()
            .map(|q| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":generated,"search":sample(5,batch)?}))
}
