//! How much information must be retained for an exact match of two sums?
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 66usize..86 {
        let d = n - 1;
        let h = n - 32;
        let target = h * h;
        // The size of a diagonal in a square grows from one to n,
        // then contracts. Equal sums count the squares of those sizes.
        // Jacobi's four-square formula is a separate control for shells.
        let shell = 8
            * (1..=target)
                .filter(|k| target % k == 0 && k % 4 != 0)
                .sum::<usize>();
        let questions = [
            (
                format!("Space x,y,z in 0..{d}; where x+y=z; count"),
                n * (n + 1) / 2,
            ),
            (
                format!("Space p,r,q,s in 0..{d}; where p+q=r+s; count"),
                (2 * n.pow(3) + n) / 3,
            ),
            (
                format!("Space w,x,y,z in -{h}..{h}; where w^2+x^2+y^2+z^2={target}; count"),
                shell,
            ),
        ];
        for (problem, expected) in questions {
            let d = discover_with_resources(&problem, Resources::default());
            let c = d.certificate.ok_or("incomplete stream")?;
            if !matches!(&c.answer,Answer::Count{count} if count==&expected.to_string())
                || c.problem != problem
                || !c.verify()
            {
                return Err("unverified count".into());
            }
            let peak = d
                .resources
                .ok_or("missing storage report")?
                .peak_table_bytes;
            let limits = Resources {
                table_bytes: peak,
                work: d.work,
                workers: None,
            };
            for short in [
                Resources {
                    table_bytes: peak - 1,
                    ..limits
                },
                Resources {
                    work: d.work - 1,
                    ..limits
                },
            ] {
                if discover_with_resources(&problem, short)
                    .certificate
                    .is_some()
                    || c.verify_with_resources(short).is_ok()
                {
                    return Err("incomplete join certified".into());
                }
            }
            cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":d.work,"peak_table_bytes":peak}));
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
