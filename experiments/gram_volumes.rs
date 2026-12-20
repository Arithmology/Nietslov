//! Do fixed lengths and the length of a sum determine sharp volume bounds?
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

fn question(d: usize, edges: bool, fixed: bool) -> String {
    let n = d + usize::from(edges);
    let mut vars = vec![];
    let mut rows = vec![];
    for i in 0..n {
        let point: Vec<_> = (0..d).map(|k| format!("p{i}x{k}")).collect();
        let squares: Vec<_> = point.iter().map(|x| format!("{x}^2")).collect();
        rows.push(format!("{}=2", squares.join("+")));
        vars.extend(point);
    }
    if fixed {
        let sums: Vec<_> = (0..d)
            .map(|k| {
                let axis: Vec<_> = (0..n).map(|i| format!("p{i}x{k}")).collect();
                format!("({})^2", axis.join("+"))
            })
            .collect();
        rows.push(format!("{}={n}", sums.join("+")));
    }
    let mut matrix = vec![];
    for i in 0..d {
        let row: Vec<_> = (0..d)
            .map(|j| {
                if edges {
                    format!("p{i}x{j}-p{d}x{j}")
                } else {
                    (0..d)
                        .map(|k| format!("p{i}x{k}*p{j}x{k}"))
                        .collect::<Vec<_>>()
                        .join("+")
                }
            })
            .collect();
        matrix.push(format!("[{}]", row.join(",")));
    }
    let mut objective = format!("det([{}])", matrix.join(","));
    if edges {
        objective += &format!("^2/{}", (1..=d).product::<usize>().pow(2));
    }
    format!(
        "Model real {}; {}; maximum {objective}",
        vars.join(","),
        rows.join("; ")
    )
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    // Direct determinants of the extremizers for d=2,3,4. The Gram
    // diagonals are 2, with off-diagonal 0 or -1/(d-1). The edge
    // Grams have diagonal 4(d+1)/d and half that off the diagonal.
    for (d, orthogonal, fixed, simplex) in [
        (2, "4", "3", "27/4"),
        (3, "8", "25/4", "512/243"),
        (4, "16", "343/27", "3125/9216"),
    ] {
        for (problem, expected) in [
            (question(d, false, false), orthogonal),
            (question(d, false, true), fixed),
            (question(d, true, false), simplex),
        ] {
            let result = discover(&problem, DEFAULT_BUDGET);
            let c = result.certificate.ok_or("missing volume certificate")?;
            if c.problem != problem
                || !matches!(&c.answer,Answer::GramExtremum{value,..} if value==expected)
                || !c.verify()
            {
                return Err(format!("unverified volume for {problem}"));
            }
            cases.push(
                json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work}),
            );
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
