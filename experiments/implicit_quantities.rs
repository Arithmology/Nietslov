//! Recover the relation in either direction. A fixed list of answers is
//! used only after discovery. Generated controls start with known pairs.
use super::sample;
use crate::{
    goal::{discover, Answer, Discovery, DEFAULT_BUDGET},
    lean, Rational, Result,
};
use serde_json::{json, Value};

const CASES: &[(&str, Option<&str>)] = &[
    ("Two distinct positive numbers have an arithmetic mean of 13 and a geometric mean of 12. What is the sum of their reciprocals?", Some("13/72")),
    ("Two positive numbers have an arithmetic mean of 10 and a harmonic mean of 6.4. Find their population standard deviation.", Some("6")),
    ("Two positive numbers have a harmonic mean of 6.4 and a sum of 20. What is the product of their squares?", Some("4096")),
    ("The population variance of two positive numbers is 9. Their mean is 9. Find the product of their reciprocals.",Some("1/72")),
    ("The mean of the squares of 2 and x is 10. Find the square of x.",Some("16")),
    ("If the average of 6, 8, 10 and a number is 9, what is the number?",Some("12")),
    ("Three positive numbers have a product of 216. Find their geometric mean.",Some("6")),
    ("The sum of three positive integers is 6. Their product is 6. Find the product of their reciprocals.",Some("1/6")),
    ("If x+y=26 and x*y=144, what is 1/x+1/y?",Some("13/72")),
    ("If x+y=11 and x*y=28, find the absolute value of (x-y).",Some("3")),
    ("Determine 1/(x+y) given x+y=6",Some("1/6")),
    ("Two numbers have a sum of 18 and a product of 65. Find the sum of their squares.",Some("194")),
    ("Two positive numbers have a sum of 18. Find their geometric mean.",None),
    ("Two positive numbers have a sum of 18 and a geometric mean of -8. Find their product.",None),
    ("The mean of the squares of 2 and x is 10. Find x.",None),
    ("The mean of 4, 8 and x is 7. Find x in inches.",None),
    ("The mean of 4, 8 and x is 7. Find x and show all steps.",None),
    ("Determine x/x given x^2=x",None),
    ("Image 0*(1/x) given x^2=x",None),
    ("If x^2=9, find the reciprocal of x.",None),
];

fn check(problem: &str, expected: Option<&str>, prove: bool) -> Result<Discovery> {
    let d = discover(problem, DEFAULT_BUDGET);
    let mut actual = None;
    if let Some(c) = &d.certificate {
        let Answer::Determined { value, .. } = &c.answer else {
            return Err(format!("wrong answer type for {problem}"));
        };
        actual = Some(value.as_str());
        if c.problem != problem || !c.verify() || (prove && !lean::verify_goal(c)?) {
            return Err(format!("proof failed for {problem}"));
        }
        if let Some(text) = &d.interpretation {
            let copy = discover(text, DEFAULT_BUDGET)
                .certificate
                .ok_or("could not replay reading")?;
            if copy.answer != c.answer || !copy.verify() {
                return Err(format!("changed reading for {problem}"));
            }
        }
    }
    if actual != expected {
        return Err(format!(
            "control mismatch for {problem}: {actual:?} instead of {expected:?}"
        ));
    }
    Ok(d)
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut answered = 0;
    for &(problem, expected) in CASES {
        let d = check(problem, expected, true)?;
        answered += usize::from(d.certificate.is_some());
        cases.push(
            json!({"problem":problem,"expected":expected,"interpretation":d.interpretation,
            "clauses":d.clauses,"certificate":d.certificate,"reason":d.reason,"work":d.work}),
        );
    }
    // With a fixed sum and product the pair is fixed up to permutation.
    // Compute the references on the generating pair, never on a solver witness.
    let mut generated = 0;
    for x in 1i64..=6 {
        for y in x..=8 {
            let s = x + y;
            let p = x * y;
            let inv = Rational::new(1.into(), x.into()) + Rational::new(1.into(), y.into());
            let h = Rational::from_integer(2.into()) / &inv;
            let facts = format!("Two positive numbers have a sum of {s} and a product of {p}.");
            for (question, v) in [
                (
                    format!("{facts} Find the sum of their reciprocals."),
                    inv.to_string(),
                ),
                (format!("{facts} Find their harmonic mean."), h.to_string()),
                (format!("{facts} Find their range."), (y - x).to_string()),
                (
                    format!("If a+b={s} and a*b={p}, find 1/a+1/b."),
                    inv.to_string(),
                ),
            ] {
                check(&question, Some(&v), false)?;
                generated += 1;
            }
        }
    }
    let timing = sample(5, || {
        Ok(CASES
            .iter()
            .map(|(q, _)| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    })?;
    Ok(json!({"cases":cases,"answered":answered,"generated":generated,"search":timing}))
}
