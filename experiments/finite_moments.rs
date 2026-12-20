//! Generate distributions independently. Compare extrema of count events
//! against an unrestricted joint law on labeled bit strings.
use crate::{
    goal::{self, Answer},
    Result,
};
use num_rational::Ratio;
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
    let mut cases = Vec::new();
    for k in 1i64..=6 {
        let q = Ratio::<i64>::new;
        let v = |p: Ratio<i64>| json!(p.to_string());
        // Positions -1 and 2, masses k and k+1.
        let m = |j| k * (-1i64).pow(j) + (k + 1) * 2i64.pow(j);
        cases.push((format!("A measure consists of two atoms at distinct real positions a and b with unknown positive masses c and d. Its moments of orders 0,1,2,3 are respectively {},{},{},{}. Find its fifth moment.",m(0),m(1),m(2),m(3)),json!(m(5).to_string())));
        // A Bernoulli mean fixes both masses.
        let p = q(1, k + 2);
        let b = q(1, 1) - p;
        cases.push((format!("Let A and B be independent and identically distributed on {{0,1}}. Given E[A]={p}, what is the least possible probability that A=B? Individual masses may vanish."),v(p*p+b*b)));
        // X^4 <= k^2 X^2. Put 1/4 at each endpoint and 1/2 at zero.
        cases.push((format!("A probability measure on [-{k},{k}] has at most three atoms. Its first three raw moments are 0,{},0 in order. What is its largest possible fourth moment?",q(k*k,2)),v(q(k.pow(4),2))));
        // Each component has working probability p.
        let a = p * p;
        cases.push((format!("Three independent components J,K,L each have a working probability strictly between 0 and 1. The probabilities of both working in pools JK, KL, LJ are respectively {a}, {a}, {a}. Find the probability that exactly two of the three work."),v(a*b*3)));
        // Conditional success probabilities 1/3 and 2/3 in two classes.
        let e = |j| p * q(1, 3i64.pow(j)) + b * q(2i64.pow(j), 3i64.pow(j));
        let ys = [1, 1, 1, 2, 2, 2, 3].map(|j| e(j).to_string()).join(", ");
        cases.push((format!("Three binary readings J,K,L are conditionally independent given a binary latent class. Class and conditional outcome probabilities are strictly positive. The expectations of J,K,L,JK,JL,KL,JKL respectively are {ys}. What is the probability that two independent subjects belong to different latent classes?"),v(p*b*2)));
    }
    let mut controls = Vec::new();
    for n in 2..=5 {
        for k in 0..=n {
            for direction in ["minimum", "maximum"] {
                let control = full_law(n, k, direction)?;
                let text=format!("{n} unbiased bits are pairwise independent. Find the {direction} probability that exactly {k} of the {n} are one.");
                cases.push((text, control["value"].clone()));
                controls.push(control);
            }
        }
    }
    let mut result = super::inferred_declarations::compare(cases)?;
    result["joint_laws"] = json!(controls);
    Ok(result)
}
