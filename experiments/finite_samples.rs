//! Independent control on ordered, unordered and repeated samples.
use crate::{
    goal::{self, Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut direct = 0;
    for n in 5..=9 {
        let mut subsets = 0;
        let mut registers = 0;
        let mut odd = 0;
        let mut low = 0;
        let mut different = 0;
        let mut largest = 0;
        for x in 1..=n {
            for y in 1..=n {
                for z in 1..=n {
                    let sum = x + y + z;
                    if x + 1 < y && y + 1 < z && sum == n + 4 {
                        subsets += 1;
                    }
                    if sum % 2 == 1 {
                        odd += 1;
                        low += x.min(y).min(z);
                    }
                    if x != y && x != z && y != z {
                        registers += i32::from(sum == n + 4);
                        different += 1;
                        largest += i32::from(x.max(y).max(z) == n);
                    }
                }
            }
        }
        let target = n + 4;
        let questions = [
            (format!("How many three-element subsets of {{1,2,...,{n}}} sum to {target} with no two consecutive integers?"), subsets.to_string()),
            (format!("Three labeled registers each contain an integer from 1 through {n}. The entries are distinct and sum to {target}. How many register settings are possible?"), registers.to_string()),
            (format!("Three independent fair {n}-sided dice. Given that their sum is odd, what is the expected smallest roll?"),Ratio::new(low,odd).to_string()),
            (format!("Draw 3 integers uniformly without replacement from 1 through {n}. What is the probability that the largest value is {n}?"),Ratio::new(largest,different).to_string()),
        ];
        for (text, expected) in questions {
            let m = Manifest::Statement {
                version: 1,
                statement: text.clone(),
            };
            let d = m.discover(DEFAULT_BUDGET)?;
            let proof = d
                .certificate()
                .ok_or_else(|| format!("no certificate for {text}"))?;
            let correct = |a: &Answer| matches!(a,Answer::Value{value}|Answer::Count{count:value} if value==&expected);
            if !correct(&proof.proof.answer) || !proof.verify_against(&m, None)? {
                return Err("sample disagrees with enumeration".into());
            }
            if let Some(c) = goal::discover(&text, DEFAULT_BUDGET).certificate {
                if !correct(&c.answer) || !c.verify() {
                    return Err("incorrect direct answer".into());
                }
                direct += 1;
            }
            let suffix = format!("{text} Exclude multiples of three.");
            let changed = Manifest::Statement {
                version: 1,
                statement: suffix.clone(),
            };
            if changed.compile()? != suffix
                || proof.verify_against(&changed, None)?
                || m.discover(d.result.work.saturating_sub(1))?
                    .certificate()
                    .is_some()
            {
                return Err("changed or interrupted sample certified".into());
            }
            let inferred = d.inferred.ok_or("no sample declaration")?;
            cases.push(json!({"expected":expected,"inferred":inferred,"certificate":proof,"work":d.result.work}));
        }
    }
    Ok(json!({"direct":direct,"manifest":cases.len(),"cases":cases}))
}
