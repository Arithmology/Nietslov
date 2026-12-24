//! Can Lean check a count, a sum or an optimum that comes from a table of
//! partial results? Every question has more choices than Lean could list.
//! The controls below are closed forms, or tables filled in by total alone.
use crate::{execute, Int, Rational, Result};
use serde_json::{json, Value};

const DICE: [i64; 6] = [1, 2, 3, 4, 5, 6];

fn names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("x{i}")).collect()
}

fn weighted(weights: &[i64]) -> String {
    let term = |(i, w): (usize, &i64)| format!("{w}*x{i}");
    let terms = weights.iter().enumerate().map(term).collect::<Vec<_>>();
    terms.join("+")
}

// The number of ways to reach each total, one position after another.
fn totals(weights: &[i64], values: &[i64]) -> Vec<i64> {
    let top = values.iter().max().unwrap() * weights.iter().sum::<i64>();
    let mut ways = vec![0; top as usize + 1];
    ways[0] = 1;
    for w in weights {
        let mut next = vec![0; ways.len()];
        for (t, n) in ways.iter().enumerate().filter(|(_, n)| **n > 0) {
            for v in values {
                next[t + (w * v) as usize] += n;
            }
        }
        ways = next;
    }
    ways
}

fn ratio(a: i64, b: i64) -> String {
    Rational::new(Int::from(a), Int::from(b)).to_string()
}

fn space(n: usize, domain: &str, conditions: &str, goal: &str) -> Value {
    let names = names(n).join(",");
    let conditions = match conditions {
        "" => String::new(),
        tests => format!("where {tests}; "),
    };
    json!({"operation":"construct","budget":10_000_000,
        "problem":format!("Space {names} in {domain}; {conditions}{goal}")})
}

fn cases() -> Vec<(&'static str, f64, Value, Value)> {
    let count = |n: i64| json!({"kind":"count","count":n.to_string()});
    let value = |v: String| json!({"kind":"value","value":v});
    let neighbors = |n: usize, op: &str, end: &str| {
        let pair = |i| format!("x{i}{op}x{}{end}", (i + 1) % n);
        (0..n).map(pair).collect::<Vec<_>>().join(" & ")
    };
    let numbers = (1..=20).collect::<Vec<i64>>();
    let sizes = (0..18).map(|i| i * i % 13 + 2).collect::<Vec<i64>>();
    let gains = (0..18).map(|i| i * 7 % 11 + 1).collect::<Vec<i64>>();
    // The best gain for every capacity, one object after another.
    let mut best = vec![0; 61];
    for (size, gain) in sizes.iter().zip(&gains) {
        for room in (*size as usize..best.len()).rev() {
            best[room] = best[room].max(best[room - *size as usize] + gain);
        }
    }
    let sevenths = totals(&numbers[..8], &[0, 1, 2, 3, 4]);
    let rest = totals(&[1; 7], &DICE);
    let chosen = |z: usize| DICE.map(|v| (v, rest.get(z - v as usize).copied().unwrap_or(0)));
    let (all, squares) = chosen(28)
        .iter()
        .fold((0, 0), |(n, s), (v, ways)| (n + ways, s + v * v * ways));
    let largest = (1..6i64).map(|k| k.pow(12)).sum::<i64>();
    let nested = names(12)
        .into_iter()
        .reduce(|largest, x| format!("max({largest},{x})"))
        .unwrap();
    vec![
        (
            "closed walks on a triangle",
            3f64.powi(20),
            space(20, "1..3", &neighbors(20, "!=", ""), "count"),
            count(2i64.pow(20) + 2),
        ),
        (
            "half of 24 positions",
            2f64.powi(24),
            space(24, "0..1", &format!("{}=12", names(24).join("+")), "count"),
            count(2_704_156),
        ),
        (
            "subsets of 1 to 20 adding up to 105",
            2f64.powi(20),
            space(20, "0..1", &format!("{}=105", weighted(&numbers)), "count"),
            count(totals(&numbers, &[0, 1])[105]),
        ),
        (
            "a total with remainder 3 modulo 7",
            5f64.powi(8),
            space(
                8,
                "0..4",
                &format!("mod({},7)=3", weighted(&numbers[..8])),
                "count",
            ),
            count(sevenths.iter().skip(3).step_by(7).sum()),
        ),
        (
            "18 objects in a bag of size 60",
            2f64.powi(18),
            space(
                18,
                "0..1",
                &format!("{}<=60", weighted(&sizes)),
                &format!("maximum {}", weighted(&gains)),
            ),
            value(best[60].to_string()),
        ),
        (
            "separate positions on a ring of 25",
            2f64.powi(25),
            space(
                25,
                "0..1",
                &neighbors(25, "+", "<=1"),
                &format!("maximum {}", names(25).join("+")),
            ),
            value("12".into()),
        ),
        (
            "mean of the largest of 12 dice",
            6f64.powi(12),
            space(12, "1..6", "", &format!("expectation {nested}")),
            value(ratio(6 * 6i64.pow(12) - largest, 6i64.pow(12))),
        ),
        (
            "ten dice adding up to 35",
            6f64.powi(10),
            space(
                10,
                "1..6",
                "",
                &format!("probability {}=35", names(10).join("+")),
            ),
            value(ratio(totals(&[1; 10], &DICE)[35], 6i64.pow(10))),
        ),
        (
            "mean square of a die when eight add up to 28",
            6f64.powi(8),
            space(
                8,
                "1..6",
                &format!("{}=28", names(8).join("+")),
                "expectation x0*x0",
            ),
            value(ratio(squares, all)),
        ),
    ]
}

pub fn study() -> Result<Value> {
    let mut rows = vec![];
    for (name, choices, request, expected) in cases() {
        let certificate = execute(&request)?["certificate"].clone();
        if certificate["answer"] != expected {
            return Err(format!(
                "{name}: {} is not {expected}",
                certificate["answer"]
            ));
        }
        let ask = |operation: &str, certificate: &Value| {
            execute(&json!({"operation":operation,"certificate":certificate,"budget":10_000_000}))
        };
        let lean = json!({"operation":"verify","verifier":"lean","certificate":certificate,"budget":10_000_000});
        if ask("verify", &certificate)?["valid"] != true || execute(&lean)?["valid"] != true {
            return Err(format!("{name}: not verified"));
        }
        let source = ask("lean_source", &certificate)?;
        let source = source.as_str().ok_or("no Lean source")?;
        // The statement must list the choices. It may not mention the table.
        let theorem = source
            .split("theorem certified")
            .nth(1)
            .ok_or("no theorem")?;
        if !source.contains("namespace Nietslov.Table") || !theorem.contains("output") {
            return Err(format!("{name}: not a proof about the listed choices"));
        }
        let mut wrong = certificate.clone();
        for field in ["count", "value"] {
            if let Some(v) = wrong["answer"].get_mut(field) {
                *v = json!("1");
            }
        }
        let refusal = ask("lean_source", &wrong).err();
        if refusal.as_deref() != Some("answer does not follow") {
            return Err(format!("{name}: an altered answer gives {refusal:?}"));
        }
        rows.push(
            json!({"question":name,"choices":choices,"answer":certificate["answer"],
            "lean_bytes":source.len(),"certificate":certificate}),
        );
    }
    // A table that Lean could not check in reasonable time has no export.
    let request = json!({"operation":"construct","problem":
        "Space a,b,c in 1..96; where a^2+b^2+c^2=3*a*b*c; count"});
    let certificate = execute(&request)?["certificate"].clone();
    let refusal = execute(&json!({"operation":"lean_source","certificate":certificate})).err();
    if refusal.as_deref() != Some("Lean table limit") {
        return Err(format!("a large table gives {refusal:?}"));
    }
    Ok(json!({"cases":rows,"beyond_the_limit":{"certificate":certificate,"refusal":refusal}}))
}
