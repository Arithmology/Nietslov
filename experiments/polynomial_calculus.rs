//! Test the forward and inverse maps on the same polynomial space.
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Int, Rational as Q, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let inputs = [
        "Differentiate (2x-3)^5",
        "Differentiate 7/3 with respect to t",
        "Find the derivative of (s^2-5s+8)/7 at s=-3/2.",
        "Find the derivative of 3u^4+8u-4 with respect to u.",
        "Let f(t)=t^3-7t+2. Find f'(3).",
        "Let g(u)=(u-1)*(u+1). What is g'(x)?",
        "Differentiate f(t)=t^4-2t^2",
        "Evaluate $\\frac{d}{dx}(x^4+3x^2-9)$.",
        "Compute $\\frac{d}{ds}s^3$.",
        "Differentiate choose(6,2)*u^3 at u=2",
        "Differentiate pvar(t,2,4)",
        "Integrate x^3+1",
        "Find an antiderivative of 7q^2-q.",
        "Integrate 5 with respect to y",
        "Integrate (x+2)^2 from -1 to 3",
        "Integrate x^4 from 2 to -2",
        "Integrate x^4 from 1/2 to 1/2",
        "Evaluate $\\int_{-2}^{3} (2x+1)\\,dx$.",
        "Compute $\\int_0^1 x^2 dx$.",
        "Find $\\int (3s^2-5s) ds$.",
        "Let p(t)=3t+7. Integrate p(x) from -1 to 1.",
        "Integrate 3 dx from -2 to 4",
        "Differentiate 1/x",
        "Differentiate x^2 with respect to y",
        "Differentiate t^2 at t=2 and provide a diagram",
        "Integrate 1/x from -1 to 1",
        "Evaluate $\\int_0^2 x^2 dy$",
        "Find f'(4)",
        "Evaluate $\\frac{d}{dx}x^2+5$",
        "Integrate 4s^13 from 2 to 8",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err(format!("unverified calculus result for {problem}"));
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}));
    }

    // Independently use a change of variable for a power of an affine
    // expression. The solver receives only the unexpanded expression.
    let mut generated = 0;
    for m in [-2i64, -1, 1, 2] {
        for b in -2i64..=2 {
            for k in 1u32..=6 {
                let f = format!("({m}x+({b}))^{k}");
                let right = 2 * m + b;
                let left = b - m;
                let slope = Int::from(i64::from(k) * m * right.pow(k - 1));
                let area = Q::new(
                    Int::from(right.pow(k + 1) - left.pow(k + 1)),
                    Int::from(m * i64::from(k + 1)),
                );
                for (q, expected) in [
                    (format!("Differentiate {f} at x=2"), slope.to_string()),
                    (format!("Integrate {f} from -1 to 2"), area.to_string()),
                ] {
                    let d = discover(&q, DEFAULT_BUDGET);
                    let c = d.certificate.ok_or("missing control answer")?;
                    if !c.verify() {
                        return Err("invalid control certificate".into());
                    }
                    let value = match c.answer {
                        Answer::Derivative { value: Some(v), .. }
                        | Answer::Integral { value: v, .. } => v,
                        _ => return Err("unexpected answer type".into()),
                    };
                    if value != expected {
                        return Err(format!("control disagreed on {q}"));
                    }
                    generated += 1;
                }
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
