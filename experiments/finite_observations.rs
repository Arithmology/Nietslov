//! An observation of a list can be fixed even when no entry is known.
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Int, Rational as Q, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let inputs = [
        "Find the mean of 17, -3, 5, and 5.",
        "What is the sample variance of [3, 5, 11]?",
        "Find the population variance of 3, 5, 11.",
        "Determine pvar(r,s,t) given r-s=2; s-t=2",
        "Solve mean(a,7,10)=6",
        "Expand sumsq(u+v,u-v)",
        "Determine dot([4,2],[p,q]) given 2p+q=7",
        "Let f(t)=mean(t,t+2,t+4). Evaluate f(7)",
        "Solve product(z-5,z+4)=0",
        "Count sumsq(r,s)=25 over 0..5",
        "If a+b=14, find the average of a and b.",
        "Compute sum(1/3,mean(3,4),product(2,5))",
        "Find the variance of 4,6,8",
        "Evaluate svar(5)",
        "Find dot([2,4],[1])",
        "Determine mean(r,s) given r-s=5",
        "Find the sum of squares of 3, 4 and 5.",
        "Solve pvar(r,s)=4",
        "Find the median of 13, -5, 2, and 7.",
        "Calculate max(7,-13,4)-min(6,-2,11)",
        "Evaluate mean(median(3,2,2), range(11,-1,7))",
        "Find the range of [4, 8, 2, 4, 9].",
        "If x+y=10, what is the mean of x, y, and 2?",
        "Find the median of x,4,7 given x=3",
        "What is 12.5% of 64?",
        "Solve 25% of x=13",
        "Find the mean of 10%, 15% and 35%.",
        "Determine dot([25%,75%],[r,s]) given r+3s=48",
        "Evaluate 17%5",
        "Find the mean of 6, 8, 10 in meters",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("unverified list observation".into());
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}));
    }

    // Fix differences, leaving an arbitrary common translation. Variance
    // can be checked independently by comparing all three pairs.
    let mut generated = 0;
    for a in -4i32..=4 {
        for b in -4i32..=4 {
            let pairs = a * a + b * b + (a + b) * (a + b);
            for (operation, divisor) in [("pvar", 9), ("svar", 6), ("mean", 0)] {
                let q = format!("Determine {operation}(r,s,t) given r-s={a}; s-t={b}");
                let d = discover(&q, DEFAULT_BUDGET);
                let actual = match d.certificate {
                    Some(c) if c.verify() => match c.answer {
                        Answer::Determined { value, .. } => Some(value),
                        _ => return Err("unexpected answer type".into()),
                    },
                    None => None,
                    _ => return Err("invalid certificate".into()),
                };
                let expected =
                    (divisor != 0).then(|| Q::new(Int::from(pairs), divisor.into()).to_string());
                if actual != expected {
                    return Err("translation control disagreed".into());
                }
                generated += 1;
            }
        }
    }

    let batch = || {
        Ok(inputs
            .iter()
            .map(|q| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":generated,"search":sample(5,batch)?}))
}
