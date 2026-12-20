//! Do fixed lower moments determine a sharp bound on the next one?
use crate::{
    goal::{discover, Answer, Resources, DEFAULT_BUDGET},
    Int, Rational, Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for d in 2..=9usize {
        for maximum in [false, true] {
            let mut sites = vec![];
            if (d % 2 == 0) == maximum {
                sites.push(-4i64)
            }
            if maximum {
                sites.push(5)
            }
            let r = (d - sites.len()) / 2;
            sites.extend((0..r).map(|i| i as i64 - 2));
            let moment = |j| {
                sites
                    .iter()
                    .enumerate()
                    .map(|(i, x)| (i as i64 + 1) * x.pow(j))
                    .sum::<i64>()
            };
            let mass = moment(0);
            let expected = Rational::new(Int::from(moment(d as u32)), Int::from(mass)).to_string();
            let slots = sites.len() + 2;
            let names = |s| {
                (0..slots)
                    .map(|i| format!("{s}{i}"))
                    .collect::<Vec<_>>()
                    .join(",")
            };
            let mut facts = vec![
                format!("Model real {}", names("u")),
                format!("nonnegative {}", names("w")),
            ];
            for i in 0..slots {
                facts.push(format!("-4<=u{i}"));
                facts.push(format!("u{i}<=5"));
            }
            let terms = |j| {
                (0..slots)
                    .rev()
                    .map(|i| {
                        if j == 0 {
                            format!("w{i}")
                        } else {
                            format!("u{i}^{j}*w{i}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("+")
            };
            for j in (0..d).rev() {
                facts.push(format!("{}={mass}*({})", moment(j as u32), terms(j)));
            }
            let task = if maximum { "maximum" } else { "minimum" };
            facts.push(format!("{task} {}", terms(d)));
            let problem = facts.join("; ");
            let result = discover(&problem, DEFAULT_BUDGET);
            let mut c = result.certificate.ok_or("no quadrature")?;
            if c.problem != problem
                || !matches!(&c.answer,Answer::Quadrature{value,..} if value==&expected)
                || c.verify_with_resources(Resources::with_work(result.work))
                    .is_err()
            {
                return Err("unverified moment bound".into());
            }
            cases.push(
                json!({"problem":problem,"expected":expected,"certificate":c,"work":result.work}),
            );
            if let Answer::Quadrature { nodes, .. } = &mut c.answer {
                nodes.pop();
            }
            if c.verify() {
                return Err("accepted an incomplete node polynomial".into());
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
