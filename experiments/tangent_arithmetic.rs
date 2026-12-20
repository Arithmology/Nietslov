//! Do rational tangent identities remain checkable as the number of terms grows?
use crate::{
    goal::{discover, Answer, BoundIdentity, DEFAULT_BUDGET},
    lean, Int, Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3..=8 {
        let names = (0..n).map(|j| format!("x{j}")).collect::<Vec<_>>();
        let sign = if n % 2 == 0 { -1 } else { 1 };
        let task = if sign == 1 { "minimum" } else { "maximum" };
        let mut terms = vec![];
        for i in 0..n {
            let mut form = names[i].clone();
            for (j, name) in names.iter().enumerate().skip(i + 1) {
                form += &format!("+({}/{})*{name}", i + 1, j + 2);
            }
            terms.push(format!(
                "({}/{})*({form}-{})^2",
                sign * (i + 2) as i32,
                2 * i + 5,
                i + 1
            ));
        }
        let problem = format!(
            "Model real {}; x{}={}; {task} {}",
            names.join(","),
            n - 1,
            n + 1,
            terms.join("+")
        );
        // The last residual is one. Back substitution can set all
        // earlier residuals to zero since their diagonal entries are one.
        let expected =
            Rational::new(Int::from(sign) * Int::from(n + 1), Int::from(2 * n + 3)).to_string();
        let d = discover(&problem, DEFAULT_BUDGET);
        let c = d.certificate.ok_or("no tangent certificate")?;
        if c.problem != problem
            || !matches!(&c.answer,Answer::Extremum{identity:Some(BoundIdentity::Tangent),value,..} if value==&expected)
            || !c.verify()
            || !lean::verify_goal(&c)?
        {
            return Err(format!("invalid tangent proof for {problem}"));
        }
        cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":d.work}));
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
