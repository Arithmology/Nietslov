//! Infer a polynomial space from an identity. Controls never enter discovery.
use crate::{
    goal::{self, DEFAULT_BUDGET},
    lean,
    operator::{discover, Condition, Problem, Term},
    Result,
};
use serde_json::{json, Value};

fn term(weight: &str, shift: &str, derivative: usize) -> Term {
    Term {
        weight: weight.into(),
        shift: shift.into(),
        derivative,
    }
}

fn point(h: &str) -> Term {
    term("1", h, 0)
}

fn at_zero(value: &str) -> Condition {
    Condition {
        terms: vec![point("0")],
        value: value.into(),
    }
}

fn question(operator: Vec<Term>, rhs: &[&str], given: Vec<Condition>, find: Vec<Term>) -> Problem {
    Problem {
        operator,
        rhs: rhs.iter().map(|x| x.to_string()).collect(),
        given,
        find,
    }
}

pub fn study() -> Result<Value> {
    let diff = vec![point("1"), term("-1", "0", 0)];
    let d = term("1", "0", 1);
    let inputs = [
        (
            question(
                vec![point("2"), term("-1", "0", 0), d.clone()],
                &["2", "0", "9"],
                vec![at_zero("1")],
                vec![point("4")],
            ),
            Some("107/3"),
        ),
        (
            question(
                diff.clone(),
                &["1", "2"],
                vec![],
                vec![point("2"), term("-1", "0", 0)],
            ),
            Some("4"),
        ),
        (
            question(
                vec![point("1"), term("-2", "0", 0), point("-1")],
                &["2"],
                vec![],
                vec![d.clone(), term("-1", "2", 1)],
            ),
            Some("-4"),
        ),
        (
            question(
                vec![term("2", "-1/2", 1)],
                &["1", "4"],
                vec![at_zero("-3")],
                vec![point("1/2")],
            ),
            Some("-2"),
        ),
        (
            question(
                vec![term("1", "0", 2)],
                &["0"],
                vec![
                    at_zero("3"),
                    Condition {
                        terms: vec![point("2")],
                        value: "7".into(),
                    },
                ],
                vec![point("-1")],
            ),
            Some("1"),
        ),
        (
            question(vec![point("1")], &["0", "0"], vec![], vec![point("5")]),
            Some("0"),
        ),
        (question(diff, &["1", "2"], vec![], vec![point("2")]), None),
        (
            question(
                vec![d.clone()],
                &["4"],
                vec![at_zero("0"), at_zero("1")],
                vec![d],
            ),
            None,
        ),
        (
            question(
                vec![point("1"), term("-1", "1", 0)],
                &["0"],
                vec![],
                vec![point("1")],
            ),
            None,
        ),
        (
            question(vec![term("1", "0", 12)], &["1"], vec![], vec![point("1")]),
            None,
        ),
        (
            question(
                vec![term("1", "0", 10)],
                &["3", "1", "7", "-4", "2"],
                vec![at_zero("9")],
                vec![term("1", "2", 10)],
            ),
            Some("33"),
        ),
        (
            question(
                vec![term("1", "0", 10)],
                &["3", "1", "7", "-4", "2"],
                vec![at_zero("9")],
                vec![term("1", "2", 8)],
            ),
            None,
        ),
    ];
    let mut cases = Vec::new();
    for (p, expected) in &inputs {
        if discover(p, 0)?.certificate.is_some() {
            return Err("an empty budget returned a certificate".into());
        }
        let r = discover(p, DEFAULT_BUDGET)?;
        if r.certificate.as_ref().map(|c| c.answer.value.as_str()) != *expected {
            return Err("unexpected operator outcome".into());
        }
        if let Some(c) = &r.certificate {
            if &c.problem != p || !c.verify() || !lean::verify_operator(c)? {
                return Err("unverified operator identity".into());
            }
        }
        cases
            .push(json!({"problem":p,"certificate":r.certificate,"reason":r.reason,"work":r.work}));
    }

    // Independently generate translated differences of cubics
    // f(x)=a*x^3+b*x+c, with an additional first derivative.
    let mut generated = 0;
    for h in [-2i64, 1, 3] {
        for a in -2..=2 {
            for b in [-3, 0, 2] {
                for c in [-1, 4] {
                    let p = Problem {
                        operator: vec![
                            point(&h.to_string()),
                            term("-1", "0", 0),
                            term("1", "0", 1),
                        ],
                        rhs: vec![
                            (a * h.pow(3) + b * (h + 1)).to_string(),
                            (3 * a * h * h).to_string(),
                            (3 * a * (h + 1)).to_string(),
                        ],
                        given: vec![at_zero(&c.to_string())],
                        find: vec![point("-3")],
                    };
                    let r = discover(&p, DEFAULT_BUDGET)?
                        .certificate
                        .ok_or("no cubic observation")?;
                    if !r.verify() || r.answer.value != (-27 * a - 3 * b + c).to_string() {
                        return Err("direct evaluation disagreed".into());
                    }
                    generated += 1;
                }
            }
        }
    }

    // Old interface with both the degree and the coefficient equations supplied.
    let assisted = "Solve a=1; -2+8*d+4*c+3*b=0; 12*d+6*c=0; -9+9*d=0; y=a+4*b+4^2*c+4^3*d";
    let baseline = || Ok(goal::discover(assisted, DEFAULT_BUDGET));
    let c = baseline()?.certificate.ok_or("missing assisted answer")?;
    let direct = || discover(&inputs[0].0, DEFAULT_BUDGET);
    let value = direct()?
        .certificate
        .ok_or("missing observation")?
        .answer
        .value;
    if !c.verify() || json!(c.answer)["values"]["y"] != value {
        return Err("assisted control disagreed".into());
    }
    Ok(
        json!({"cases":cases,"generated":generated,"assisted":assisted,"value":value,
        "assisted_time":super::sample(25,baseline)?,"discovery_time":super::sample(25,direct)?}),
    )
}
