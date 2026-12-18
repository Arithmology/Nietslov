//! Can the solver recover a complete statement and its target before search?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    ("Two positive numbers have a sum of 18 and a product of 65. Find the sum of their squares.",Some("194")),
    ("The sum of two positive integers is 17 and their product is 60. What is the average of their squares?",Some("169/2")),
    ("Let m and n be real numbers. Their product is 18 and their sum is 11. Find the sum of their cubes.",Some("737")),
    ("Suppose that r and t are distinct positive integers such that r+t=9 and r*t=14. Find their mean.",Some("9/2")),
    ("Let x be a positive number. If x^2=9, find x.",Some("3")),
    ("Let u be an integer. If 2u=5, find u.",None),
    ("Let x and y be numbers. If x+y=10, determine the square of their sum.",Some("100")),
    ("Let x and y be numbers. If x+y=10, determine their product.",None),
    ("The three numbers x, y and w have an average of 6 and w=10. What is x+y?",Some("8")),
    ("Let a and b be positive real numbers. If a+b=11 and a*b=28, find a^2+b^2.",Some("65")),
    ("A quadratic polynomial f satisfies f(0)=3, f(1)=5 and f(-1)=7. Find f(4).",Some("47")),
    ("Let f be a cubic polynomial with real coefficients. If f(1)=9 and f(-1)=1, what is the mean of f(1) and f(-1)?",Some("5")),
    ("Let p be a polynomial of degree at most 2. If p(0)=9, p(1)=6 and p(-1)=8, find the coefficient of x^2 in p.",Some("-2")),
    ("A quadratic function h satisfies h(0)=1 and h(2)=7. Find the leading coefficient of h.",None),
    ("Let g be a quadratic polynomial. The leading coefficient of g is 4 and g(1)=10. Compute g(-1)+g(1)-2g(0).",Some("8")),
    ("Let A=(1,3) and B=(4,7). Find the distance between A and B.",Some("5")),
    ("Let P=(2,3) and Q=(10,5). M is the midpoint of P and Q. Find the x-coordinate of M.",Some("6")),
    ("Let h be a real number. Let P=(0,3), R=(2,h) and T=(4,11). If P, R and T are collinear, determine h.",Some("7")),
    ("Given A=(3,2) and M=(5,4), let B be a point. If M is the midpoint of A and B, what is the y-coordinate of B?",Some("6")),
    ("Let P=(0,0) and R=(4,3). If the distance between P and R is 7, find the x-coordinate of P.",None),
    ("Two numbers have a sum of 18 and a product of 65. Find the square of their sum.",Some("324")),
    ("Two real numbers have a sum of 18 and a product of 65. Find the product of their squares.",Some("4225")),
    ("Two positive integers have a sum of 18 and a product of 65. Find their sum in inches.",None),
    ("Let x be a real number. If x^2=9, find x.",None),
    ("Let u be a real number. If 2u=5, find u.",Some("5/2")),
    ("A polynomial f of degree at most 2 satisfies f(0)=3, f(1)=5 and f(-1)=7. What is the constant term of f?",Some("3")),
    ("A polynomial f of degree 2 satisfies f(0)=3, f(1)=5 and f(-1)=7. Determine the leading coefficient of f.",Some("3")),
    ("A quadratic polynomial f satisfies f(0)=3, f(1)=5 and f(-1)=7. Find h(4).",None),
    ("Let x and y be positive integers. If x+y=4 and x*y=4, what is x+y?",Some("4")),
    ("Let x and y be distinct positive integers. If x+y=4 and x*y=4, what is x+y?",None),
    ("Let x and y be real numbers. If x+y=10, determine the sum of their squares.",None),
    ("Let A=(1,3) and B=(4,7). Find the distance between A and C.",None),
    ("Let P=(2,3) and Q=(10,5). M is the midpoint of P and Q. Find the y-coordinate of M.",Some("4")),
    ("Let P=(2,3) and Q=(10,5). M is the midpoint of P and Q. Find M.",None),
    ("The sum of two positive integers is 17 and their product is 60. Find both integers.",None),
    ("A positive number x satisfies x^2=25. Find x.",Some("5")),
    ("Let x, y and z be numbers. z=2. The sum of x and y is 7 and their product is 12. Find x*y.",None),
    ("Let x be a number. The sum of x and 1,234 is 1235. Find x.",None),
    ("Let x be a number. If x=2, find 1/2x.",None),
    ("The sum of three numbers x, y and z is 12. The sum of x and y equals their mean. Find z.",None),
];

fn test(q: &str, expected: Option<&str>, prove: bool) -> Result<Value> {
    let d = discover(q, DEFAULT_BUDGET);
    let mut value = None;
    if let Some(c) = &d.certificate {
        let text = d.interpretation.as_ref().ok_or("missing interpretation")?;
        let derived = d
            .clauses
            .iter()
            .flat_map(|x| x.statements.iter().cloned())
            .collect::<Vec<_>>()
            .join("; ");
        if *text != format!("Model {derived}")
            || discover(text, d.work)
                .certificate
                .is_none_or(|copy| copy.answer != c.answer)
        {
            return Err(format!("recovered model failed replay for {q}"));
        }
        if c.problem != q || !c.verify() || (prove && !lean::verify_goal(c)?) {
            return Err(format!("invalid proof for {q}"));
        }
        value = match &c.answer {
            Answer::Value { value } | Answer::Determined { value, .. } => Some(value.as_str()),
            _ => return Err(format!("unexpected answer kind for {q}")),
        };
    }
    if value != expected {
        return Err(format!("independent control failed for {q}"));
    }
    Ok(
        json!({"problem":q, "interpretation": d.interpretation,"clauses": d.clauses, "certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}),
    )
}

pub fn study() -> Result<Value> {
    let cases = CASES
        .iter()
        .map(|(q, v)| test(q, *v, true))
        .collect::<Result<Vec<_>>>()?;
    let mut generated = 0;
    for x in 1..=6 {
        for y in 1..=6 {
            let sum = x + y;
            let prod = x * y;
            let v = x * x + y * y;
            // Keep the oracle outside the solver. Change names, order, scope
            // and answer type while preserving or altering the observation.
            for (q,expected) in [
                (format!("Two positive integers have a sum of {sum} and a product of {prod}. Find the sum of their squares."),Some(v)),
                (format!("Let a and b be positive integers. If a*b={prod} and a+b={sum}, determine b^2+a^2."),Some(v)),
                (format!("The product of two numbers is {prod} and their sum is {sum}. Find the square of their sum."),Some(sum*sum)),
                (format!("Two real numbers have a sum of {sum}. Find the sum of their squares."),None),
                (format!("Two numbers have a sum of {sum} and a product of {prod}. Find their sum and product."),None),
                (format!("Let P=({x},{y}) and Q=({y},{x}). Let M be the midpoint of P and Q. Find the x-coordinate of Z."),None),
            ]{
                test(&q,expected.map(|m|m.to_string()).as_deref(),false)?;
                generated+=1;
            }
        }
    }
    let batch = || {
        Ok(CASES
            .iter()
            .map(|(q, _)| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":generated,"search":sample(5,batch)?}))
}
