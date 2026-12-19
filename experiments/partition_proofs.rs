//! Hold the incidence pattern fixed while changing the density of eligible subsets.
use super::draw_reductions::square;
use crate::{
    goal::{partition_proof, PartitionScope},
    linear, Rational, Result,
};
use serde_json::{json, Value};

// Generate a signed control from the kernel of the line-sum matrix.
// Sorting discards the labels before the draw is given to the solver.
fn sparse(n: usize) -> Result<String> {
    let line = |step, start| {
        let mut row = vec![Rational::default(); n * n];
        for i in 0..n {
            row[start + i * step] = Rational::from_integer(1.into());
        }
        row
    };
    let matrix: Vec<_> = (0..n)
        .map(|i| line(1, i * n))
        .chain((0..n).map(|i| line(n, i)))
        .chain([line(n + 1, 0), line(n - 1, n - 1)])
        .collect();
    let mut weights = vec![Rational::default(); n * n];
    let mut coefficient = 1;
    for vector in linear::nullspace(&matrix)?.basis {
        coefficient = coefficient * 37 % 10007;
        for (x, y) in weights.iter_mut().zip(vector) {
            *x += y * Rational::from_integer((60 * coefficient).into());
        }
    }
    weights.sort();
    let input = weights
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    Ok(square(n).replace(&format!("1..{}", n * n), &format!("[{input}]")))
}

pub fn study() -> Result<Value> {
    use PartitionScope::*;
    let mut cases = vec![];
    for (problem, scope) in [
        (
            "Space draw a,b,c,d from [-1,-1,1,1]; let t=a+b; where c+d=t; count".to_string(),
            Count,
        ),
        (square(3), Count),
        (sparse(5)?, Count),
        (square(5), Algorithm),
        (square(5), FirstPair),
    ] {
        let proof = partition_proof(&problem, scope, 1 << 24)?;
        if !proof.verify()? {
            return Err(format!("invalid partition proof for {problem}"));
        }
        cases.push(json!({"reduction":proof,"verified_scope":scope}));
    }
    Ok(json!({"cases":cases}))
}
