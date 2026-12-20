//! Do two assignments leave the same question after a prefix?
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use num_rational::Ratio;
use serde_json::{json, Value};

// The k selected sites of a labeled cycle leave k positive gaps. Mark a
// selected site, count compositions of n-k, then erase the mark.
fn cycle_mean(n: usize) -> String {
    let (mut count, mut total, mut ways) = (1, 0, 1);
    for k in 1..=n / 2 {
        ways = ways * (n - 2 * k + 2) * (n - 2 * k + 1) / (k * (n - k));
        count += ways;
        total += k * ways;
    }
    Ratio::new(total, count).to_string()
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let mut check = |problem: String, expected: String| -> Result<()> {
        let result = discover(&problem, DEFAULT_BUDGET);
        let c = result.certificate.as_ref().ok_or("projection missing")?;
        if !matches!(&c.answer, Answer::Value{value}|Answer::Count{count:value} if value==&expected)
            || c.problem != problem
            || !c.verify()
        {
            return Err("invalid finite projection".into());
        }
        let short = discover(&problem, result.work - 1);
        if short.certificate.is_some() {
            return Err("interrupted projection certified".into());
        }
        cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work,"interrupted":short.reason}));
        Ok(())
    };
    for n in 13..=24 {
        let v = (0..n).map(|i| format!("x{i}")).collect::<Vec<_>>();
        let names = v.join(",");
        let clauses = |rows: Vec<String>| rows.join(" & ");
        let occupied = clauses(
            (0..n)
                .map(|j| format!("{}+{}<=1", v[j], v[(j + n - 1) % n]))
                .collect(),
        );
        let signed = clauses(
            v.chunks_exact(4)
                .map(|x| format!("(1-{})+{}={}+{}", x[0], x[1], x[2], x[3]))
                .collect(),
        );
        let triples = clauses(
            v.chunks_exact(3)
                .map(|x| format!("{}>0", x.join("+")))
                .collect(),
        );
        let pairs = clauses(
            v.chunks_exact(2)
                .map(|x| format!("{}=1", x.join("+")))
                .collect(),
        );
        let side = |k: usize| {
            v.chunks_exact(2)
                .map(|p| p[k].as_str())
                .collect::<Vec<_>>()
                .join("+")
        };
        let implication = clauses(
            (0..n)
                .map(|j| format!("{}*{}={}", v[j], v[(j + n - 1) % n], v[j]))
                .collect(),
        );
        // Independent signs have six ways to balance per block. Each
        // triple excludes one choice. The two sides of each pair sum to
        // one. Implication around a cycle leaves two constant assignments.
        let controls = [
            (
                format!("where {occupied}; expectation {}", v.join("+")),
                cycle_mean(n),
            ),
            (
                format!("where {signed}; count"),
                (6usize.pow((n / 4) as u32) << (n % 4)).to_string(),
            ),
            (
                format!("probability {triples}"),
                Ratio::new(7usize.pow((n / 3) as u32), 8usize.pow((n / 3) as u32)).to_string(),
            ),
            (
                format!("where {pairs}; maximum ({})*({})", side(0), side(1)),
                ((n / 2).pow(2) / 4).to_string(),
            ),
            (format!("where {implication}; count"), "2".into()),
        ];
        for (question, expected) in controls {
            let problem = format!("Space {names} in 0..1; {question}");
            check(problem, expected)?;
        }
    }
    // A product of n binomials has 2^n terms. On binary axes its
    // sum separates into n copies of the same two-point sum.
    for n in 6..=8 {
        let v = (0..n).map(|i| format!("x{i}")).collect::<Vec<_>>();
        for k in 1..=4usize {
            let product = v
                .iter()
                .map(|x| format!("({k}+{x})"))
                .collect::<Vec<_>>()
                .join("*");
            check(
                format!("Space {} in 0..1; sum {product}", v.join(",")),
                (2 * k + 1).pow(n).to_string(),
            )?;
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
