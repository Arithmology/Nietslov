//! Give the engine only the equations and objective. Compare its conclusion
//! with a direct evaluation of an independently constructed point.
use crate::{
    goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    let mut check = |problem: String, expected: i64, kind: BoundIdentity| -> Result<()> {
        let result = discover(&problem, DEFAULT_BUDGET);
        let mut c = result.certificate.ok_or("no cubic bound")?;
        if c.problem != problem
            || !matches!(&c.answer,Answer::Extremum{identity:Some(id),value,..} if id==&kind && value==&expected.to_string())
            || c.verify_with_resources(Resources::with_work(result.work))
                .is_err()
        {
            return Err("unverified cubic bound".into());
        }
        cases.push(
            json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work}),
        );
        if let Answer::Extremum { value, .. } = &mut c.answer {
            *value = (expected + 1).to_string()
        }
        if c.verify() {
            return Err("accepted a changed bound".into());
        }
        Ok(())
    };
    for n in 3..=7i64 {
        let var = |i: i64, j: i64| format!("t{}x{}", i.min(j), i.max(j));
        let (mut vars, mut diag, mut norm, mut cube) = (vec![], vec![], vec![], vec![]);
        for i in 0..n {
            diag.push(var(i, i));
            for j in 0..n {
                if i <= j {
                    vars.push(var(i, j))
                }
                norm.push(format!("{}^2", var(i, j)));
                for k in 0..n {
                    cube.push(format!("{}*{}*{}", var(k, i), var(i, j), var(j, k)));
                }
            }
        }
        // A diagonal matrix with entries n-1, -1, ..., -1.
        let s = n * (n - 1);
        let problem = format!(
            "Model real {}; {}={s}; {}=0; maximum ({})^2",
            vars.join(","),
            norm.join("+"),
            diag.join("+"),
            cube.join("+")
        );
        check(
            problem,
            ((n - 1).pow(3) - (n - 1)).pow(2),
            BoundIdentity::CenteredTrace,
        )?;
    }
    for k in 1..=4i64 {
        // In homogeneous coordinates with j ones and the rest zero,
        // this form evaluates to j(j-k)². One axis is fixed at one.
        let mut terms = vec![];
        for i in 0..4 {
            for j in i..4 {
                for l in j..4 {
                    let a = match (i == j, j == l) {
                        (true, true) => (1 - k).pow(2),
                        (false, false) => 6,
                        _ => 3 - 2 * k,
                    };
                    if a == 0 {
                        continue;
                    }
                    let mut term = format!("{a:+}");
                    for h in 0..3 {
                        let power = 2 * [i, j, l].into_iter().filter(|&v| v == h).count();
                        if power != 0 {
                            term += &format!("*u{h}^{power}")
                        }
                    }
                    terms.push(term)
                }
            }
        }
        let problem = format!("Model real u0,u1,u2; minimum 11{}", terms.concat());
        check(problem, 11, BoundIdentity::CubicSupport)?;
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
