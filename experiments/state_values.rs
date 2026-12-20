//! Independent controls for mixtures, absorption and partial observations.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 1..=6 {
        // Equal mixing by either player forces payoff k.
        let z = 2 * k;
        cases.push((format!("In a zero-sum game the row player maximizes and the column player minimizes. The row payoff matrix is [[0,{z}],[{z},0]]. Both may randomize. Find the value of the game."),json!(k.to_string())));
        // Jointly equal outcomes have mass a+d+e+h, where a-d=h-e=k.
        // Set d=e=0 and a=h=k. This meets both remaining restrictions.
        cases.push((format!("Let a,b,c,d,e,f,g,h be the nonnegative percentages in the eight cells of (treatment, outcome if untreated, outcome if treated), in binary order 000 to 111. Observed (treatment,actual outcome) percentages are 25,25,25,25 in binary order. The percentages with positive potential outcomes under no treatment and treatment are respectively {} and {}. Assume c>=d and f>=h. What is the largest possible percentage with different potential outcomes?",50+k,50-k),json!((100-2*k).to_string())));
    }
    // With two or three parents every mixed state has absorption chance
    // 1/n. With four, exchange of types leaves two classes. Enumerating
    // parent words gives 136u-54v=256 and 160v-128u=256.
    for (n, a, v) in [
        (2, 1, "2"),
        (3, 1, "3"),
        (3, 2, "3"),
        (4, 1, "107/29"),
        (4, 2, "132/29"),
        (4, 3, "107/29"),
    ] {
        cases.push((format!("In a population of {n}, the next generation consists of {n} independent uniform choices of parents with replacement. Offspring inherit the parent's type. With {a} of type A and {} of type B initially, what is the expected number of generations to fixation?",n-a),json!(v)));
    }
    super::inferred_declarations::compare(cases)
}
