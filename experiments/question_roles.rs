//! Can the solver retain what was asked across different wordings?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let inputs = [
        "Let p = 7 and q = 3. What is p^2-q^2?",
        "Suppose that a+b=9. Find the square of a+b.",
        "If the sum of m and n is 18, what is twice the sum of m and n?",
        "The sum of a and b is 17. If a-b=5, find their product.",
        "Given that x+y=10 and x-y=4, determine the product of x and y.",
        "If twice u is 14, find the cube of u.",
        "If x is 2 and y is 7, what is the square of the sum of x and y?",
        "Let x be 6. Compute the sum of the square of x and twice x.",
        "What is the quotient of 27 and 6?",
        "What is the product of the sum of 4 and 1 and the sum of 5 and 7?",
        "What number is 12.5% of 96?",
        "What percent of 45 is 12?",
        "What fraction of 9 is 15?",
        "18 is 30% of what number?",
        "Find the zeros of the polynomial t^2-6t+8.",
        "Find all solutions to the equation (3x+2)(x-5)=0.",
        "Solve for r: 4r+7=23.",
        "Solve 4u^2=25 for u.",
        "Solve the system of equations a+b=4 and a-b=8.",
        "Expand the expression (u+v)^3.",
        "Factor the polynomial t^2-16.",
        "If \\(x+y=12\\), what is \\((x+y)^2\\)?",
        "Let $a=2$, $b=5$. Calculate $a^2+b^2$.",
        "Find the value of \\(s^2+t^2\\) given \\(s+t=5\\) and \\(s-t=1\\).",
        "Solve for z: 2w=12.",
        "What percent of 0 is 0?",
        "Find the zeros of x^2+y^2.",
        "If x is 3, find y in centimeters.",
        "Solve for t: t^2=9 using a graph.",
        "What is twice the sum of 4 and 7 rounded to two decimals?",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            let text = d.interpretation.as_ref().ok_or("missing interpretation")?;
            let replay = discover(text, DEFAULT_BUDGET);
            if c.problem != problem
                || !c.verify()
                || !lean::verify_goal(c)?
                || replay.interpretation.is_some()
                || replay.certificate.as_ref().map(|r| &r.answer) != Some(&c.answer)
            {
                return Err("unverified interpretation".into());
            }
        }
        cases.push(json!({"problem":problem,"interpretation":d.interpretation,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}));
    }

    // Use known pairs to generate the givens only. The product needs
    // both equations, whereas the squared sum needs just one.
    let mut generated = 0;
    for x in -4i32..=4 {
        for y in -4i32..=4 {
            let (s, d) = (x + y, x - y);
            for (q,expected) in [
                (format!("Given that the sum of u and v is {s} and u minus v is {d}, find the product of u and v."),Some(x*y)),
                (format!("If the sum of u and v is {s}, find the product of u and v."),None),
                (format!("If the sum of u and v is {s}, find the square of the sum of u and v."),Some(s*s)),
                (format!("A number plus ({x}) is {s}. What is the number?"),Some(y)),
            ] {
                let r = discover(&q,DEFAULT_BUDGET);
                if r.interpretation.is_none() {return Err(format!("missing interpretation for {q}"));}
                let actual = match r.certificate {
                    Some(c) if c.verify()=>match c.answer {
                        Answer::Determined{value,..}=>Some(value),
                        _=>return Err("unexpected answer type".into()),
                    },
                    None=>None,
                    _=>return Err("invalid control certificate".into()),
                };
                if actual!=expected.map(|v|v.to_string()){return Err(format!("control disagreed on {q}"));}
                generated+=1;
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
