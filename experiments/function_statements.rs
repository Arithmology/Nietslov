//! Recover functions and recurrence rules without supplying coordinates.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut questions = vec![];
    for n in 2..=6 {
        let p = |x: i32| x * x + n * x - 3;
        for (a, h) in [(0, 1), (-1, 2)] {
            let inputs = (0..3)
                .map(|i| a + i * h)
                .map(|t| format!("p({t})={}", p(t)))
                .collect::<Vec<_>>()
                .join(", ");
            questions.extend([
                (format!("A real polynomial p of degree at most two satisfies {inputs}. Find p({n})."),json!(p(n).to_string())),
                (format!("A real quadratic polynomial p satisfies {inputs}. Find p(p(0))."),json!(p(p(0)).to_string())),
                (format!("A polynomial p over the rationals of degree at most two satisfies {inputs}. Determine p({n})-p(0)."),json!((p(n)-p(0)).to_string())),
            ]);
        }
        // The shifted square has two inverse stages. The absolute-value
        // equation gives a pair of quadratics centered at ±1/2.
        let root = n.isqrt();
        let preimages = if root * root == n {
            json!({"kind":"square_preimages","variable":"u","center":"0","squares":[[(n-root).to_string(),1],[(n+root).to_string(),1]]})
        } else {
            json!({"kind":"nested_preimages","variable":"u","center":"0","offsets":[n.to_string(),n.to_string()]})
        };
        questions.extend([
            (format!("Let g(z)=z^2-{n}. Find every real u with g(g(u))=0."),preimages),
            (format!("Find all real a satisfying |a^2-{n}|=|a|."),json!({"kind":"quadratic_branches","variable":"a","branches":[["1/2",format!("{}/4",4*n+1)],["-1/2",format!("{}/4",4*n+1)]]})),
            (format!("An integer sequence starts at b_1=1, b_2={n} and satisfies b_(j+2)=b_(j+1)+b_j for every positive integer j. Find b_6."),json!((5*n+3).to_string())),
        ]);
    }
    let mut report = super::inferred_declarations::compare(questions)?;
    let mut tables = Vec::new();
    for n in 9..=16 {
        // Add each successive odd integer. Submit the rule first to
        // ensure that the compiler checks dependencies in index order.
        let input = Manifest::from_value(&json!({"version":1,"given":{"I":format!("1..{n}")},
            "unknowns":{"f":{"type":"function","from":"I","to":"integer"}},
            "constraints":[{"forall":{"k":"I"},"where":"k>1","require":"f(k)=f(k-1)+2*k-1"},"f(1)=1"],
            "goal":{"find":format!("f({n})")}}))?;
        let d = input.discover(DEFAULT_BUDGET)?;
        let c = d.certificate().ok_or("missing right-hand side")?;
        if !matches!(&c.proof.answer,Answer::Value{value} if value==&(n*n).to_string())
            || !c.verify_against(&input, None)?
        {
            return Err("invalid ordered table".into());
        }
        tables.push(json!({"expected":n*n,"certificate":c,"work":d.result.work}));
    }
    report["tables"] = json!(tables);
    Ok(report)
}
