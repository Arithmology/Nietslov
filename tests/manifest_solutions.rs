use nietslov::{
    goal::{Answer, Resources, DEFAULT_BUDGET},
    lean,
    manifest::{Certificate, Manifest},
};
use serde_json::{json, Value};

fn solve(m: Value) -> Certificate {
    let m = Manifest::from_value(&m).unwrap();
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let c = d.certificate().unwrap();
    assert!(c.verify_against(&m, None).unwrap());
    assert!(m
        .discover(d.result.work - 1)
        .unwrap()
        .certificate()
        .is_none());
    c
}

fn equation(domain: &str, expression: &str) -> Value {
    json!({"version":1,"unknowns":{"x":domain},"constraints":[expression],"goal":{"solve":"all"}})
}

fn pairs(domain: &str, expression: &str) -> Value {
    let mut m = equation(domain, expression);
    m["unknowns"]["y"] = json!(domain);
    m
}

#[test]
fn point_coordinates_and_cardinality_are_part_of_the_claim() {
    let mut c = solve(pairs("0..2", "x+y=2"));
    assert_eq!(
        json!(c.proof.answer),
        json!({"kind":"points","variables":["x","y"],"points":[[0,2],[1,1],[2,0]]})
    );
    let Answer::Points { points, .. } = &mut c.proof.answer else {
        unreachable!()
    };
    points.pop();
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    let mut reversed = pairs("D", "y+2*x=2");
    reversed["given"] = json!({"n":2,"D":"0..n"});
    let answer = solve(reversed).proof.answer;
    assert_eq!(
        json!(answer),
        json!({"kind":"points","variables":["y","x"],"points":[[0,1],[2,0]]})
    );
    assert_eq!(solve(pairs("natural", "y+2*x=2")).proof.answer, answer);
    assert_eq!(
        json!(solve(pairs("0..2", "x+y=5")).proof.answer)["points"],
        json!([])
    );
}

#[test]
fn unsupported_shapes_and_list_limits_never_drop_points() {
    let mut narrower = pairs("0..2", "x+y=2");
    narrower["unknowns"]["y"] = json!("0..1");
    for m in [
        narrower,
        pairs("0..2", "x=1"),
        pairs("integer", "x+y=2"),
        pairs("0..3", "x+y>=2"),
    ] {
        assert!(Manifest::from_value(&m).unwrap().compile().is_err());
    }
    let Answer::Points { points, .. } = solve(pairs("0..255", "x+y=255")).proof.answer else {
        panic!()
    };
    assert_eq!(points.len(), 256);
    let m = Manifest::from_value(&pairs("0..256", "x+y=256")).unwrap();
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    assert!(d.certificate().is_none());
    assert_eq!(d.result.reason.as_deref(), Some("too many points to list"));
}

#[test]
fn signed_solutions_require_exact_domain_and_complete_factorization() {
    let c = solve(equation("integer", "x^2=9"));
    assert_eq!(json!(c.proof.answer)["values"], json!(["-3", "3"]));
    assert_eq!(
        c.verify_against(&c.manifest, Some(Resources::with_work(0)))
            .unwrap_err(),
        "budget exhausted"
    );
    let r = solve(equation("real", "x^2=9"));
    assert!(!r.verify_against(&c.manifest, None).unwrap());
    let mut switched = c.clone();
    switched.proof.answer = r.proof.answer;
    assert!(!switched.verify_against(&c.manifest, None).unwrap());
    let c = solve(equation("integer", "-3*(2*x+1)*(x-2)^2=0"));
    assert_eq!(json!(c.proof.answer)["values"], json!(["2"]));
    for change in 0..4 {
        let mut bad = c.clone();
        let Answer::IntegerRoots {
            values, factors, ..
        } = &mut bad.proof.answer
        else {
            unreachable!()
        };
        match change {
            0 => values.clear(),
            1 => values.push("2".into()),
            2 => {
                factors.remove(0);
            }
            _ => factors[1].multiplicity = 1,
        }
        assert!(!bad.verify_against(&c.manifest, None).unwrap());
    }
    let empty = solve(equation("integer", "(2*x-1)*(3*x+1)=0"));
    assert_eq!(json!(empty.proof.answer)["values"], json!([]));
    for eq in ["x=x", "x^2=2", "(x-1)*(x^2+1)=0", "x/2=1"] {
        let m = Manifest::from_value(&equation("integer", eq)).unwrap();
        assert!(
            m.discover(DEFAULT_BUDGET).unwrap().certificate().is_none(),
            "{eq}"
        );
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_the_original_integer_domain_and_the_empty_set() {
    for m in [
        pairs("0..2", "x+y=2"),
        pairs("natural", "y+2*x=2"),
        pairs("0..3", "x+y=8"),
        equation("integer", "x^2=9"),
        equation("integer", "(2*x-1)*(3*x+1)=0"),
        equation("integer", "-3*(2*x+1)*(x-2)^2=0"),
        equation("integer", "x=-7"),
    ] {
        assert!(lean::verify_goal(&solve(m).proof).unwrap());
    }
}
