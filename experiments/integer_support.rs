//! Bounds in an intermediate coordinate and exclusions of positive supports.
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 2u64..=13 {
        let mut controls = vec![];
        for h in 1u64..=3 {
            // Bounded scan for comparison only. The certificate must
            // independently prove no solution beyond the scan helps.
            let expected = (0..=48)
                .filter_map(|x| {
                    let t = h * x;
                    let square = k * k * t * (t + 1) * (2 * t + 1) / 6;
                    let y = square.isqrt();
                    (y * y == square).then_some(x + y)
                })
                .max()
                .unwrap();
            controls.push((
                format!(
                    "Model natural x,y; {}*({h}*x)*({h}*x+1)*({}*x+1)=6*y^2; maximum x+y",
                    k * k,
                    2 * h
                ),
                expected,
            ));
        }
        // The last two controls follow directly from the zero product.
        // In the first two, Fermat's descent excludes simultaneous
        // positivity. The boundary assignments attain the constants.
        controls.extend([
            (
                format!(
                    "Model natural a,b,c; a>=1; a^4+{}*b^4=c^2; maximum {k}*b+2",
                    k.pow(4)
                ),
                2,
            ),
            (
                format!("Model natural a,b,c; a^4+b^4=c^2; minimum 7-{k}*a*b"),
                7,
            ),
            (
                format!("Model natural a,b,c; a*b+c^2=0; maximum {k}*a*b+3*c"),
                0,
            ),
            (format!("Model natural a,b,c; a*b=0; maximum {k}+a*b*c"), k),
        ]);
        for (problem, expected) in controls {
            let r = discover(&problem, DEFAULT_BUDGET);
            let c = r.certificate.as_ref().ok_or("integer optimum missing")?;
            if !matches!(&c.answer,Answer::Extremum{value,..} if value==&expected.to_string())
                || c.problem != problem
                || !c.verify()
                || discover(&problem, r.work - 1).certificate.is_some()
            {
                return Err("unverified integer optimum".into());
            }
            cases
                .push(json!({"problem":problem,"expected":expected,"certificate":c,"work":r.work}));
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
