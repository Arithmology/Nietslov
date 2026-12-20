//! Compile finite sets and named expressions. Compare against both a
//! flat declaration and an independent exhaustive count.
use crate::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
    Result,
};
use serde_json::{json, Value};

fn count(input: &Manifest, expected: usize) -> Result<Value> {
    let inspection = input.inspect()?;
    let result = input.discover(DEFAULT_BUDGET)?;
    let c = result.certificate().ok_or("missing count")?;
    if result.compiled != inspection.compiled
        || !matches!(&c.proof.answer,Answer::Count{count} if count==&expected.to_string())
        || !c.verify_against(input, None)?
        || input.discover(0)?.certificate().is_some()
    {
        return Err("unconfirmed count".into());
    }
    Ok(
        json!({"certificate":c,"work":result.result.work,"coordinates":inspection.coordinates.len()}),
    )
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 3..=5 {
        let edges = (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
            .collect::<Vec<_>>();
        let mut clauses = Vec::new();
        let mut triangles = Vec::new();
        for (e, &(a, b)) in edges.iter().enumerate() {
            for c in b + 1..n {
                let location = |edge| edges.iter().position(|&x| x == edge).unwrap();
                let (f, g) = (location((a, c)), location((b, c)));
                clauses.push(format!("not all_equal(x({e}),x({f}),x({g}))"));
                triangles.push((1 << e) | (1 << f) | (1 << g));
            }
        }
        let expected = (0..1usize << edges.len())
            .filter(|&word| {
                triangles
                    .iter()
                    .all(|&triangle| word & triangle != 0 && word & triangle != triangle)
            })
            .count();
        let compact = Manifest::from_value(
            &json!({"version":1,"given":{"V":format!("0..{}",n-1)},
            "unknowns":{"x":{"type":"function","from":"subsets(V,2)","to":"0..1"}},
            "constraints":[{"forall":{"T":"subsets(V,3)"},"require":"not all_equal(e in subsets(T,2): x(e))"}],"goal":{"count":"x"}}),
        )?;
        let flat = Manifest::from_value(&json!({"version":1,
            "unknowns":{"x":{"type":"function","from":format!("0..{}",edges.len()-1),"to":"0..1"}},
            "constraints":clauses,"goal":{"count":"x"}}))?;
        if compact.compile()? != flat.compile()? {
            return Err("edge expansion mismatch".into());
        }
        cases.push(json!({"independent":expected,"compact":count(&compact,expected)?,"flat":count(&flat,expected)?}));
    }
    for n in 2..=6 {
        let expected = (0..1usize << n)
            .filter(|word| {
                let count = word.count_ones() as usize;
                count * (n - count) >= n - 1
            })
            .count();
        let d = Manifest::from_value(&json!({"version":1,"given":{"I":format!("1..{n}")},
            "unknowns":{"b":{"type":"function","from":"I","to":"0..1"}},
            "definitions":{"totalPairs":{"value":"sum(i in I, j in I where i<j: diff(i,j)^2)"},
                "diff":{"indices":{"u":"I","v":"I"},"where":"u<v","value":"b(u)-b(v)"}},
            "constraints":[format!("totalPairs>={}",n-1)],"goal":{"count":"all"}}))?;
        cases.push(json!({"independent":expected,"compact":count(&d,expected)?}));
    }
    for n in [4, 6, 8] {
        // For centered x, the fourth difference sum equals
        // n sum(x^4) + 3 sum(x^2)^2 >= 4 sum(x^2)^2.
        // Equal numbers of -1/2 and 1/2 attain both prescribed sums.
        let expected = (n * n / 4).to_string();
        let d = Manifest::from_value(&json!({"version":1,"given":{"I":format!("1..{n}")},
            "unknowns":{"p":{"type":"function","from":"I","to":"real"}},
            "definitions":{"gap":{"indices":{"u":"I","v":"I"},"where":"u<v","value":"p(u)-p(v)"}},
            "constraints":[format!("sum(i in I,j in I where i<j: gap(i,j)^2)={expected}")],
            "goal":{"minimum":"sum(i in I,j in I where i<j: gap(i,j)^4)"}}))?;
        let r = d.discover(DEFAULT_BUDGET)?;
        let c = r.certificate().ok_or("missing minimum")?;
        if !matches!(&c.proof.answer, Answer::Extremum {value, ..} if *value == expected)
            || !c.verify_against(&d, None)?
            || d.discover(0)?.certificate().is_some()
        {
            return Err("unconfirmed minimum".into());
        }
        cases
            .push(json!({"independent":expected,"compact":{"certificate":c,"work":r.result.work}}));
    }
    Ok(json!({"verified":cases.len(),"cases":cases}))
}
