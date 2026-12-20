//! Enumerate short intervals and evaluate small integer powers directly.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for m in 3u32..=9 {
        let n = 7 * m + 1;
        let exactly = (1..n)
            .filter(|x| {
                [m, m + 1, m + 2]
                    .into_iter()
                    .filter(|d| *x % d == 0)
                    .count()
                    == 1
            })
            .count();
        let both = (0..=n)
            .filter(|x| (x % m == 1 || x % 4 == 2) && x % 5 != 0)
            .count();
        let square = (1..=n).filter(|x| x * x % m == 1).count();
        let least = (1..=m * (m + 1))
            .find(|x| x % m == 0 && x % (m + 1) == 1)
            .unwrap();
        let v = m.pow(4) + m + 2;
        for (text,answer) in [
            (format!("How many positive integers strictly below {n} are divisible by exactly one of {m}, {} and {}?",m+1,m+2),exactly.to_string()),
            (format!("Count the integers t from 0 through {n} inclusive such that either t is 1 modulo {m} or t is 2 modulo 4 (or both), and t is not divisible by 5."),both.to_string()),
            (format!("How many positive x at most {n} have x^2 congruent to {} modulo {m}?",m+1),square.to_string()),
            (format!("Find the least positive multiple of {m} that leaves remainder 1 upon division by {}.",m+1),least.to_string()),
            (format!("What is the remainder of {m}^4+{m}+2 upon division by 13?"),(v%13).to_string()),
            (format!("Find the last two decimal digits of {m}^4+{m}+2."),(v%100).to_string()),
        ]{cases.push((text,json!(answer)))}
    }
    super::inferred_declarations::compare(cases)
}
