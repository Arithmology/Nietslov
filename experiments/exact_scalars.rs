//! Can a closed operation feed any of the existing representations?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Int, Rational as Q, Result,
};
use serde_json::{json, Value};

fn compare(q: &str, expected: Option<String>) -> Result<()> {
    let result = discover(q, DEFAULT_BUDGET);
    let actual = match result.certificate {
        Some(c) if c.verify() => match c.answer {
            Answer::Value { value } => Some(value),
            _ => return Err("wrong control answer type".into()),
        },
        None => None,
        _ => return Err("invalid control certificate".into()),
    };
    if actual != expected {
        return Err(format!("control disagreed on {q}"));
    }
    Ok(())
}

pub fn study() -> Result<Value> {
    let inputs = [
        "Determine (x+y)^2 given x+y=choose(8,3)",
        "Solve 3x=choose(8,3)",
        "Evaluate $\\binom{10}{3}/\\sqrt{25}$",
        "Find the greatest common divisor of 96 and 54.",
        "Find the least common multiple of 12 and 28.",
        "Calculate mod(647,19)",
        "Evaluate floor(-9/4)+ceil(-9/4)",
        "Evaluate sqrt(49/81)+abs(-5/9)",
        "Find the square root of 0.81",
        "Compute 8!/(3!*5!)",
        "Evaluate choose(3,5)+0!",
        "Evaluate gcd(7!,lcm(12,18))",
        "Compute sqrt(choose(9,2))",
        "Compute median(floor(2.4),sqrt(16),abs(-3))",
        "Solve (x-sqrt(9))*(x+gcd(4,6))=0",
        "Count x+y=choose(5,2) over nonnegative integers",
        "Determine x-y given x-y=median(-2,3,7)",
        "Sum choose(6,2)*j for j=1..n",
        "Sum sqrt(4)*j for j=1..9",
        "Let f(t)=sqrt(16)*t. Evaluate f(4!)",
        "Factor x^2-choose(9,2)",
        "Expand (x+ceil(7/3))^2",
        "Compute sqrt(5)",
        "Find mod(10,0)",
        "Compute (-2)!",
        "Calculate choose(3/2,1)",
        "Determine sqrt(x) given x=4",
        "Evaluate sqrt(-4)",
        "Compute 6!!",
        "Find the square root of 9 rounded to one decimal place.",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err("unverified composition".into());
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}));
    }

    let mut generated = 0;
    for n in 0u32..=10 {
        // Count subsets by cardinality, independently of binomial arithmetic.
        let mut sizes = vec![0; n as usize + 2];
        for bits in 0..1u32 << n {
            sizes[bits.count_ones() as usize] += 1;
        }
        for (k, size) in sizes.iter().enumerate() {
            compare(&format!("Evaluate choose({n},{k})"), Some(size.to_string()))?;
            generated += 1;
        }
        for d in 1..=11 {
            compare(
                &format!("Evaluate sqrt({}/{})", n * n, d * d),
                Some(Q::new(Int::from(n), Int::from(d)).to_string()),
            )?;
            generated += 1;
        }
        // Strictly between consecutive squares.
        compare(&format!("Evaluate sqrt({})", (n + 1) * (n + 1) + 1), None)?;
        generated += 1;
    }

    let batch = || {
        Ok(inputs
            .iter()
            .map(|q| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":generated,"search":sample(5,batch)?}))
}
