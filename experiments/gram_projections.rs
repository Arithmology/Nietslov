//! Can a single rank certificate handle three different objectives?
use crate::{
    goal::{discover, Answer, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

fn point(i: usize, k: usize) -> String {
    format!("p{i}a{k}")
}
fn dot(i: usize, j: usize, d: usize) -> String {
    let terms: Vec<_> = (0..d)
        .map(|k| format!("{}*{}", point(i, k), point(j, k)))
        .collect();
    format!("({})", terms.join("+"))
}
fn problem(n: usize, d: usize, family: &str) -> String {
    let names: Vec<_> = (0..n)
        .flat_map(|i| (0..d).map(move |k| point(i, k)))
        .collect();
    let mut rows = vec![format!("Model real {}", names.join(","))];
    if family == "diameter" {
        let mut terms = vec![];
        for i in 0..n {
            for j in 0..i {
                let edge: Vec<_> = (0..d)
                    .map(|k| format!("({}-{})^2", point(i, k), point(j, k)))
                    .collect();
                rows.push(format!("{}<=1", edge.join("+")));
                terms.extend(edge);
            }
        }
        rows.push(format!("maximum {}", terms.join("+")));
    } else {
        for i in 0..n {
            let norm: Vec<_> = (0..d).map(|k| format!("{}^2", point(i, k))).collect();
            rows.push(format!("{}=1", norm.join("+")));
        }
        if family == "frame" {
            let mut terms = vec![];
            for i in 0..n {
                for j in 0..n {
                    terms.push(format!("{}^2", dot(i, j, d)));
                }
            }
            rows.push(format!("minimum {}", terms.join("+")));
        } else {
            // Each new unit vector measures one oriented edge.
            let mut edge = d + 1;
            let mut terms = vec![];
            for i in 0..=d {
                for j in 0..i {
                    terms.push(format!("{}-{}", dot(i, edge, d), dot(j, edge, d)));
                    edge += 1;
                }
            }
            rows.push(format!("maximum ({})^2", terms.join("+")));
        }
    }
    rows.join("; ")
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    // For diameter, repeat a regular simplex twice. For correlations,
    // align each measuring vector with the edge of a regular simplex.
    // The frame controls have d equal nonzero eigenvalues n/d.
    for (family, n, d, expected) in [
        ("diameter", 4, 1, "4"),
        ("diameter", 6, 2, "12"),
        ("diameter", 8, 3, "24"),
        ("frame", 3, 3, "3"),
        ("frame", 5, 3, "25/3"),
        ("frame", 8, 3, "64/3"),
        ("edges", 3, 1, "4"),
        ("edges", 6, 2, "27"),
        ("edges", 10, 3, "96"),
    ] {
        let question = problem(n, d, family);
        let result = discover(&question, DEFAULT_BUDGET);
        let c = result
            .certificate
            .ok_or_else(|| format!("missing projection for {question}"))?;
        if c.problem != question
            || !matches!(&c.answer,Answer::GramExtremum{value,..} if value==expected)
            || c.verify_with_resources(Resources::with_work(result.work))
                .is_err()
        {
            return Err("unverified projection".into());
        }
        cases.push(json!({"problem":question,"family":family,"expected":expected,"certificate":c,"work":result.work}));
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
