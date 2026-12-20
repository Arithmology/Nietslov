//! Generate distributions independently. Compare extrema of count events
//! against an unrestricted joint law on labeled bit strings.
use crate::{
    goal::{self, Answer},
    Result,
};

use serde_json::{json, Value};

fn full_law(n: usize, k: usize, direction: &str) -> Result<Value> {
    let sum = |words: Vec<usize>| {
        words
            .iter()
            .map(|j| format!("m{j}"))
            .collect::<Vec<_>>()
            .join("+")
    };
    let words = (0..1usize << n).collect::<Vec<_>>();
    let total = sum(words.clone());
    let mut model = vec![
        format!("Model nonnegative {}", total.replace('+', ",")),
        format!("{total}=1"),
    ];
    let mass = |mask: usize| sum(words.iter().copied().filter(|j| j & mask == mask).collect());
    for i in 0..n {
        model.push(format!("2*({})=1", mass(1 << i)));
        for j in 0..i {
            model.push(format!("4*({})=1", mass((1 << i) | (1 << j))));
        }
    }
    let event = sum(words
        .into_iter()
        .filter(|j| j.count_ones() as usize == k)
        .collect());
    model.push(format!("{direction} {event}"));
    let control = goal::discover(&model.join("; "), 1_000_000_000);
    let proof = control
        .certificate
        .as_ref()
        .ok_or("missing joint law control")?;
    if !proof.verify() {
        return Err("invalid joint law control".into());
    }
    let Answer::Extremum { value, .. } = &proof.answer else {
        return Err("expected extremum".into());
    };
    Ok(json!({"value":value,"work":control.work,"certificate":proof}))
}

pub fn study() -> Result<Value> {
    let mut result =
        super::declarations::compare(include_str!("declarations/finite-moments.jsonl"))?;
    let mut controls = Vec::new();
    for n in 2..=5 {
        for k in 0..=n {
            for direction in ["minimum", "maximum"] {
                controls.push(full_law(n, k, direction)?);
            }
        }
    }
    let rows = result["cases"].as_array().unwrap();
    for (row, law) in rows[rows.len() - controls.len()..].iter().zip(&controls) {
        if row["expected"] != law["value"] {
            return Err("joint law mismatch".into());
        }
    }
    result["joint_laws"] = json!(controls);
    Ok(result)
}
