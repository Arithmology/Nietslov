use nietslov::{
    api, execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::{json, Value};

const EXAMPLES: &[&str] = &[
    "quotient",
    "quotient_power",
    "tangent",
    "discriminant",
    "nested",
    "absolute",
    "matrix_difference",
    "trace_power",
    "pick_filter",
];

fn solve(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q}: {:?}", d.reason));
    assert!(c.verify(), "{q}");
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none(), "{q}");
    c
}

#[test]
fn exact_answers_and_tampered_witnesses() {
    let spec = api::specification("construct").unwrap();
    for key in EXAMPLES {
        let req = &spec[format!("{key}_example")];
        let c = solve(req["problem"].as_str().unwrap());
        assert_eq!(execute(req).unwrap()["certificate"], json!(c));
        let mut bad = json!(c);
        match *key {
            "tangent" | "discriminant" => bad["answer"]["identity"] = Value::Null,
            "quotient" => bad["projection"] = Value::Null,
            "quotient_power" => bad["projection"]["quadratic"]["square"] = json!("11"),
            "nested" => bad["answer"]["offsets"][1] = json!("4"),
            "absolute" => bad["answer"]["branches"][1][0] = json!("1/2"),
            "trace_power" => bad["answer"]["example"]["d"] = json!("7"),
            "pick_filter" => bad["answer"]["count"] = json!("9"),
            _ => bad["answer"]["value"] = json!("0"),
        }
        let tampered: Certificate = serde_json::from_value(bad).unwrap();
        assert!(!tampered.verify(), "{key}");
        assert!(tampered.lean_source().is_err(), "{key}");
    }
}

#[test]
fn preserve_domains_and_observation() {
    for problem in [
        "Determine u/u given u^2=u over the reals",
        "Determine (u^2-1)/(u-1) given u=1 over the reals",
        "Determine 1/(1/u) given u=0 over the reals",
        "Determine 1/u given u^2=9 over the reals",
        "Solve abs(u^2-8)=abs(u) over the complex numbers",
        "Solve abs(u^2+8)=abs(u) over the reals",
        "Solve abs(u^2-8)=abs(v) over the reals",
        "Model real p,q; p^2-q^2=1; minimum p",
        "Model real p,q; p^2+q^2=1; q>0; maximum p",
        "Model positive u,v,w; u+v+w=6; u*v+v*w+w*u=9; minimum u*v*w",
        "Evaluate det([[1]]+[[1,2]])",
    ] {
        assert!(
            discover(problem, DEFAULT_BUDGET).certificate.is_none(),
            "{problem}"
        );
    }
    let spec = api::specification("construct").unwrap();
    let trace = spec["trace_power_example"]["problem"].as_str().unwrap();
    for changed in [
        trace.replace("real ", "positive "),
        trace.replacen("g,h,k]]", "g,h,h]]", 1),
        trace.replace("; find", "; a=0; find"),
        trace.replace("=-6", "=c"),
    ] {
        assert!(
            discover(&changed, DEFAULT_BUDGET).certificate.is_none(),
            "{changed}"
        );
    }
    assert_eq!(
        json!(solve("Solve t^2=abs(-3)+abs(-1) over the reals").answer)["roots"],
        json!([["-2", 1], ["2", 1]])
    );
    assert_eq!(json!(solve("Evaluate det([[1]]^2)").answer)["value"], "1");
    assert_eq!(
        json!(solve("Solve x^4-10*x^2+22=0").answer)["offsets"],
        json!(["3", "5"])
    );
}

#[test]
fn generated_translations_and_scalings() {
    for x in -2..=2 {
        for y in 1..=4 {
            let q = format!("Model real a,b; 2*((a-({x}))^2+(b-({y}))^2)=8; maximum (3*a+4*b)/2");
            let expected = nietslov::Rational::new((3 * x + 4 * y + 10).into(), 2.into());
            assert_eq!(json!(solve(&q).answer)["value"], expected.to_string());
            let q = format!("Determine 1/t given t={} over the reals", y + 1);
            assert_eq!(json!(solve(&q).answer)["value"], format!("1/{}", y + 1));
        }
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn replay_generated_branches_and_bounds() {
    for q in [
        "Solve x^4-10*x^2+22=0",
        "Model real a,b; 2*((a-2)^2+(b+1)^2)=8; minimum (3*a+4*b)/2",
        "Model real a,b,c; a+b+c=6; a*b+b*c+c*a=9; maximum 7-2*a*b*c",
        "Space pick a,b from [1,1,2,4]; pick r,s from [3,5,7]; where a!=b; count",
    ] {
        let c = solve(q);
        assert!(lean::verify_goal(&c).unwrap(), "{q}");
    }
}
