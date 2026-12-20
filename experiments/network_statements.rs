//! Use series conductances, a direct cut, one-step odds and a two-state
//! stationary law as independent controls for weighted observations.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for h in 1..=7 {
        let q = |a, b| json!(Ratio::new(a, b).to_string());
        // Resistances in series add. The boundary voltage drop is two.
        cases.push((format!("An undirected electrical network has nodes L,M,R. The edges and conductances are LM {h}, MR 3. Set L to 2 volts and R to 0. Find the total current leaving L."),q(6*h,h+3)));
        cases.push((format!("A network carries nonnegative real flows x,y on arcs LM, MR respectively. Conserve flow at M. Shared capacities are x<={h}, y<=4. Maximize total flow from L to R."),q(h.min(4),1)));
        for (pay,factor) in [
            ("Find the probability of ending at Y.",1),
            ("Pay (1/2)^N if the walk ends at Y and zero at Z, where N counts all steps including the final one. Find the expected payout.",2),
        ]{
            cases.push((format!("A walk starts at X and ends on first hitting Y or Z. Transition probabilities are proportional to these weights. X: Z 2, Y {h}. {pay}"),q(h,factor*(h+2))));
        }
        // Opposite jumps have weights 1 and h, hence stationary masses
        // h/(h+1) and 1/(h+1). The two unequal ordered pairs are disjoint.
        cases.push((format!("On states 1 through 2 the transition matrix of a Markov chain is 1/{} times [[{h},1],[{h},1]]. Two independent copies are each in their stationary distribution. What is the probability that their states differ by exactly one?",h+1),q(2*h,(h+1)*(h+1))));
    }
    super::inferred_declarations::compare(cases)
}
