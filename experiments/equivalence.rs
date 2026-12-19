//! Hold the mathematics fixed as the request and its representation change.
use crate::{execute, goal, lean, Rational, Result};
use serde_json::{json, Value};

fn check(cases: &mut Vec<Value>, problem: &str, expected: Option<String>) -> Result<()> {
    check_quantity(cases, problem, expected, None)
}

fn check_quantity(
    cases: &mut Vec<Value>,
    problem: &str,
    expected: Option<String>,
    unit: Option<&str>,
) -> Result<()> {
    let d = goal::discover(problem, goal::DEFAULT_BUDGET);
    let response = execute(&json!({"operation":"construct","problem":problem}))?;
    if response["certificate"] != json!(d.certificate)
        || response["interpretation"] != json!(d.interpretation)
        || response["answer"]["value"] != json!(expected)
        || response["unit"] != json!(unit)
        || d.unit.as_deref() != unit
    {
        return Err(format!("request mismatch for {problem}"));
    }
    match (&d.certificate, &expected) {
        (Some(c), Some(_)) if c.problem == problem && c.verify() && lean::verify_goal(c)? => {}
        (None, None) => {}
        _ => return Err(format!("failed equivalence control for {problem}")),
    }
    let preview = goal::discover(problem, 0);
    if preview.work != 0
        || preview.certificate.is_some()
        || preview.interpretation != d.interpretation
        || preview.unit != d.unit
        || d.certificate.is_some() && preview.reason.as_deref() != Some("budget exhausted")
    {
        return Err(format!("inspection changed the reading for {problem}"));
    }
    if let Some(reading) = &d.interpretation {
        let replay = goal::discover(reading, goal::DEFAULT_BUDGET);
        if replay.unit != d.unit
            || replay.certificate.map(|c| c.answer)
                != d.certificate.as_ref().map(|c| c.answer.clone())
        {
            return Err(format!("interpretation changed the answer for {problem}"));
        }
    }
    let mut case = json!({"problem":problem,"expected":expected,"interpretation":d.interpretation,
        "reason":d.reason,"certificate":d.certificate,"work":d.work});
    if let Some(unit) = unit {
        case["unit"] = json!(unit);
    }
    cases.push(case);
    Ok(())
}

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for i in 1..=20 {
        let (a, b) = (1000 + i, 2000 + 2 * i);
        for (op, value) in [
            ("sum", (a + b).to_string()),
            ("product", (a * b).to_string()),
            (
                "average",
                Rational::new((a + b).into(), 2.into()).to_string(),
            ),
        ] {
            check(
                &mut cases,
                &format!("Find the {op} of {a} and {b}."),
                Some(value),
            )?;
            check(
                &mut cases,
                &format!("Find the {op} of 1,{i:03} and 2,{:03}.", 2 * i),
                None,
            )?;
        }
        let square = i * i;
        for (expr, value) in [("x", i), ("x+0", i), ("1*x", i), ("2*x", 2 * i)] {
            check(
                &mut cases,
                &format!("Model positive x; x^2={square}; find {expr}"),
                Some(value.to_string()),
            )?;
        }
        for expr in ["R.perimeter", "4*R.side"] {
            check(
                &mut cases,
                &format!("Theory R:Square; R.area={square}; find {expr}"),
                Some((4 * i).to_string()),
            )?;
        }
        // Direct enumeration of both admissible points, independent of the index.
        let expr = format!("{i}*r*s+{i}");
        let values = [0, 1].map(|r| i * r * (1 - r) + i);
        if values[0] != values[1] {
            return Err("varying control".into());
        }
        for question in [
            format!("Determine {expr} given r+s=1 over nonnegative integers"),
            format!("Space r,s in 0..1; where r+s=1; find {expr}"),
            format!("Model natural r,s; r+s=1; find {expr}"),
            format!("Theory r,s:natural; r+s=1; find {expr}"),
        ] {
            check(&mut cases, &question, Some(values[0].to_string()))?;
        }
    }
    for (problem, expected) in [
        (
            "Two nonnegative integers have a sum of 1. Find their product.",
            Some("0"),
        ),
        ("Find the sum of [1,000].", Some("1")),
        ("Model positive x; x^2=9; find -2*x+1", Some("-5")),
        ("Model positive x; x^2=9; find x/2", Some("3/2")),
        ("Model natural r,s; r+s=1; r>0; s>0; find r*s", None),
        ("Model integer r,s; r+s=1; find r*s", None),
        ("Model nonnegative r,s; r+s=1; find r*s", None),
        ("Model natural r,s; r+s=2; find r*s", None),
        ("Model real x; positive y; x^2=9; find 2*x", None),
    ] {
        check(&mut cases, problem, expected.map(str::to_owned))?;
    }
    follow_up(&mut cases)?;
    replay(&mut cases)?;
    composition(&mut cases)?;
    let proved = cases
        .iter()
        .filter(|case| !case["certificate"].is_null())
        .count();
    Ok(json!({"proved":proved,"abstained":cases.len()-proved,"cases":cases}))
}

// Keep the original controls in order for evidence comparisons.
fn follow_up(cases: &mut Vec<Value>) -> Result<()> {
    for d in (2..=24).filter(|d| !(2..=4).any(|x| x * x == *d)) {
        for problem in [
            format!("Model real x; x^2={d}; find x^4"),
            format!("Theory x:real; x^2={d}; find x^4"),
            format!("Let x be a real number. If x^2={d}, find x^4."),
        ] {
            check(cases, &problem, Some((d * d).to_string()))?;
        }
        // No integer witness. Ordered irrational witnesses remain unsupported.
        for kind in ["integer", "positive"] {
            check(cases, &format!("Model {kind} x; x^2={d}; find x^4"), None)?;
        }
    }

    for i in 1..=20 {
        // Both feasible points (0,1) and (1,0) give i for either target.
        let product = format!("{i}*x*y+{i}");
        for facts in [
            "natural x,y; x+y=1",
            "natural x,y; x+y=1; x>=0",
            "integer x,y; x+y=1; x>=0; y>=0",
        ] {
            check(
                cases,
                &format!("Model {facts}; find {product}"),
                Some(i.to_string()),
            )?;
        }
        for facts in ["integer x,y; x+y=1", "natural x,y; x+y=1; x>0; y>0"] {
            check(cases, &format!("Model {facts}; find {product}"), None)?;
        }
        let gap = format!("{i}*abs(x-y)");
        let square = i * i;
        for problem in [
            format!("Determine {gap} given x+y=1 over nonnegative integers"),
            format!("Model natural x,y; x+y=1; find {gap}"),
            format!("Theory x,y:natural; x+y=1; find {gap}"),
            format!("Space x,y in 0..1; where x+y=1; find {gap}"),
            format!("Find the absolute value of x given x^2={square}"),
            format!("Determine the absolute value of x given x^2={square}"),
            format!("Determine abs(x) given x^2={square}"),
            format!("What is the absolute value of x if x^2={square}?"),
        ] {
            check(cases, &problem, Some(i.to_string()))?;
        }

        let j = i + 1;
        for (op, value) in [
            ("sum", (2 * j).to_string()),
            ("average", j.to_string()),
            (
                "product",
                Rational::new(((2 * i + 1) * (2 * j + 1)).into(), 4.into()).to_string(),
            ),
        ] {
            check(cases, &format!("Find the {op} of {i},5 and {j},5."), None)?;
            check(
                cases,
                &format!("Find the {op} of {i}.5 and {j}.5."),
                Some(value),
            )?;
        }
    }
    for i in 1..=20 {
        for bound in [
            format!("n<={i}"),
            format!("n<{}", i + 1),
            format!("2*n<={}", 2 * i + 1),
            format!("n<{}; mod(n,1)=0", i + 1),
        ] {
            check(
                cases,
                &format!("Model natural n; {bound}; maximum n"),
                Some(i.to_string()),
            )?;
        }
    }
    Ok(())
}

// The same numeric value can denote different quantities. An inferred
// variable can also require a different witness from a declared real.
fn replay(cases: &mut Vec<Value>) -> Result<()> {
    for k in 3..=10 {
        let square = k * k;
        let sum = 2 * k;
        // x,y = k ± sqrt(d). Use a square, a nonsquare and no real pair.
        for d in [4, 2, -2] {
            let product = square - d;
            let value = (2 * (square + d)).to_string();
            check(
                cases,
                &format!("The product of x and y is {product}. If x+y={sum}, find x^2+y^2."),
                (d == 4).then_some(value.clone()),
            )?;
            check(
                cases,
                &format!("Model real x,y; x*y={product}; x+y={sum}; find x^2+y^2"),
                (d >= 0).then_some(value),
            )?;
        }
        for u in ["cm", "m"] {
            check_quantity(
                cases,
                &format!(
                    "A cube has volume {} {u}³. Calculate its side in {u}.",
                    k * k * k
                ),
                Some(k.to_string()),
                Some(u),
            )?;
        }
        check_quantity(
            cases,
            &format!("Measure A:Motion; A={k} km; A=20 min; find A.speed in km/h"),
            Some((3 * k).to_string()),
            Some("km/h"),
        )?;
        check_quantity(
            cases,
            &format!("Measure T:Motion; T={} m; T=2 s; find T.speed", 2 * k),
            Some(k.to_string()),
            Some("m/s"),
        )?;

        // Both signs give the same magnitude. Both nonnegative integer
        // pairs summing to one give a gap of one.
        for problem in [
            format!("Let x be a real number. If x^2={square}, find the absolute value of x."),
            format!("Theory x:real; x^2={square}; find abs(x)"),
            format!("Model real x; x^2={square}; find abs(x)"),
            format!("Model integer x; x^2={square}; find abs(x)"),
            format!("Model natural x; x^2={square}; find abs(x)"),
            format!("Model integer n; n<{}; maximum n", k + 1),
            format!("Model integer n; 2*n<={}; maximum n", 2 * k + 1),
            format!("Model integer n; n> -1; n<{}; maximum n", k + 1),
            format!("Model natural x,y; x+y=1; x>=-1; find {k}*abs(x-y)"),
            format!("Model natural x,y; x+y=1; x<=1; find {k}*abs(x-y)"),
            format!("Model natural x,y; x+y=1; x!=2; find {k}*abs(x-y)"),
        ] {
            check(cases, &problem, Some(k.to_string()))?;
        }
        // The extra condition removes the only zero gap, (1,1).
        check(
            cases,
            &format!("Model natural x,y; x+y=2; x!=1; find {k}*abs(x-y)"),
            Some((2 * k).to_string()),
        )?;
        check(
            cases,
            &format!("Model integer n; 2*n<={}; maximum n", 1 - 2 * k),
            Some((-k).to_string()),
        )?;
        check(
            cases,
            &format!("Model integer x; x^2={square}; x!={k}; x!=-{k}; find abs(x)"),
            None,
        )?;
        check(
            cases,
            &format!("Model natural x,y; x+y=1; x>0; y>0; find {k}*abs(x-y)"),
            None,
        )?;
    }
    Ok(())
}

// Vary the form of a premise or target while holding the admissible
// answers fixed. Include a negative control for each kind of evidence.
fn composition(cases: &mut Vec<Value>) -> Result<()> {
    for k in 5_i32..=24 {
        // Only (k-1, 1) survives. The last condition removes it too.
        let facts = format!("x+y={k}; x>{}; x!={k}", k - 2);
        let natural = format!("Model natural x,y; {facts}");
        for expr in ["x*y", "abs(x*y)", "x", "abs(x)"] {
            check(
                cases,
                &format!("{natural}; find {expr}"),
                Some((k - 1).to_string()),
            )?;
        }
        for extra in ["", "; x>=0"] {
            check(
                cases,
                &format!("Model integer x,y; {facts}; y>=0{extra}; find abs(x*y)"),
                Some((k - 1).to_string()),
            )?;
        }
        check(cases, &format!("{natural}; x<1; find abs(x*y)"), None)?;

        // The negative root would make the square root and reciprocal undefined.
        let square = k * k;
        let a = square - 1;
        let roots = format!("Model real z; z^2={}", a * a);
        for (expr, value) in [
            ("z+1", square),
            ("abs(z+1)", square),
            ("abs(z)+1", square),
            ("sqrt(z+1)", k),
            ("sqrt(abs(z)+1)", k),
        ] {
            check(
                cases,
                &format!("{roots}; z>0; find {expr}"),
                Some(value.to_string()),
            )?;
        }
        for z in ["z", "abs(z)"] {
            check(
                cases,
                &format!("{roots}; z>0; find 1/({z}+{a})"),
                Some(format!("1/{}", 2 * a)),
            )?;
        }
        check(cases, &format!("{roots}; find sqrt(z+1)"), None)?;

        // Each closed calculation yields k². Both signs of t have magnitude k.
        let fourth = square * square;
        let binomial = format!("choose({k},1)^2");
        for rhs in [
            square.to_string(),
            format!("{k}*{k}"),
            format!("sqrt({fourth})"),
            binomial.clone(),
        ] {
            check(
                cases,
                &format!("Model real t; t^2={rhs}; find abs(t)"),
                Some(k.to_string()),
            )?;
        }
        check(
            cases,
            &format!("Model real t; t^2={binomial}; find t^2"),
            Some(square.to_string()),
        )?;
        check(
            cases,
            &format!("Model real t; t^2=sqrt(-{fourth}); find abs(t)"),
            None,
        )?;

        // k²+1 lies strictly between consecutive squares.
        let d = square + 1;
        for (expr, value) in [
            ("r^2", d),
            ("abs(r^2)", d),
            ("(r^2)/(r^2)", 1),
            ("floor(r^2)", d),
        ] {
            check(
                cases,
                &format!("Model real r; r^2={d}; find {expr}"),
                Some(value.to_string()),
            )?;
        }
        check(
            cases,
            &format!("Model integer r; r^2={d}; find abs(r^2)"),
            None,
        )?;
    }
    Ok(())
}
