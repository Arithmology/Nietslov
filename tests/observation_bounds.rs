use nietslov::{
    api, execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, expected: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(
        matches!(&c.answer,Answer::Determined{value,..}|Answer::Extremum{value,..} if value==expected)
    );
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn an_entire_region_can_exclude_a_root_without_fixing_the_inputs() {
    let q = "Model real x,y; (x+y)^2=49; x>=-4; y> -3; find x+y";
    let mut c = solved(q, "7");
    assert_eq!(c.projection.as_ref().unwrap().excluded, [("-7".into(), 1)]);
    c.problem = c.problem.replace("> -3", ">= -3");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
    assert!(discover(&c.problem, DEFAULT_BUDGET).certificate.is_none());
    solved(
        "Model positive p,q; p*q=42; p^2+q^2=85; find 3*p+3*q-70",
        "-31",
    );
    solved(
        "Model real x,y; (x-y)^2=16; x>=3; y<=4; x+y=10; find x-y",
        "4",
    );
}

#[test]
fn a_bound_needs_an_admissible_original_witness() {
    for q in [
        "Model real x; x>=5; x<=-1; maximum x",
        "Model real x; x>=1; maximum x",
        "Model real x,y; x>3; y>=1; minimum x+y",
        "Model real x; x>=0; x!=0; minimum x",
        "Model integer x; x<=5/2; x>2; maximum x",
        "Model real a,b; a+b=10; a*b<25; minimum a^2+b^2",
        "Model real a,b; a+b=10; a*b<16; minimum a^2+b^2",
        "Model real x; x>=1; minimum 1/x",
        "Model real x; x>=1; find x",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
    solved("Model integer x; x<=5/2; maximum x", "2");
    solved("Model integer x; x>=-3; minimum x/4", "-3/4");
    solved("Model real x,y; x>=1; y>=2; x+y<10; minimum 2*x+3*y", "8");
    solved("Model real x; x=5; maximum x^2", "25");
    // The projected endpoint is loose. At a=b=5 the true minimum is attained.
    solved("Model real a,b; a+b=10; a*b<=40; minimum a^2+b^2", "50");
}

#[test]
fn replay_checks_the_original_objective_point_and_dual_identity() {
    let spec = api::specification("construct").unwrap();
    let req = &spec["bound_example"];
    let result = execute(req).unwrap();
    let c = solved(req["problem"].as_str().unwrap(), "39");
    assert_eq!(result["certificate"], json!(c));
    for (field, v) in [
        ("/answer/weights/0/1", json!("-9/5")),
        ("/answer/weights/0/1", json!("1/0")),
        ("/answer/weights/0/0", json!(999)),
        ("/answer/weights/1/0", json!(2)),
        ("/answer/weights", json!([])),
        ("/answer/value", json!("38")),
        ("/answer/example/u", json!("5")),
        ("/answer/example/v", json!("4")),
        ("/depth", json!(1)),
        ("/problem", json!(c.problem.replace("maximum", "minimum"))),
        ("/problem", json!(c.problem.replace("<=17", "<17"))),
        ("/problem", json!(c.problem.replace("4*u", "5*u"))),
    ] {
        let mut bad = json!(c);
        *bad.pointer_mut(field).unwrap() = v;
        let fake: Certificate = serde_json::from_value(bad).unwrap();
        assert!(!fake.verify(), "{field}");
        assert!(fake.lean_source().is_err(), "{field}");
    }
    let mut false_bound = solved("Model real x; x>=2; minimum x", "2");
    false_bound.problem = false_bound.problem.replace("minimum", "maximum");
    let Answer::Extremum { weights, .. } = &mut false_bound.answer else {
        unreachable!()
    };
    weights[0].1 = "-1".into();
    assert!(!false_bound.verify());
}

#[test]
fn a_lifted_equality_can_control_a_nonlinear_objective() {
    let mut c = solved(
        "Model real a,b; a+b=10; a*b<=16; minimum 3*a^2+3*b^2+1",
        "205",
    );
    let Answer::Extremum { example, .. } = &mut c.answer else {
        unreachable!()
    };
    // Satisfies every premise but fails to attain the claimed endpoint.
    example.insert("a".into(), "9".into());
    example.insert("b".into(), "1".into());
    assert!(!c.verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rechecks_both_the_bound_and_attainment() {
    for (q, v) in [
        (
            "Model positive p,q; p*q=42; p^2+q^2=85; find 3*p+3*q-70",
            "-31",
        ),
        (
            "Model real a,b; a+b=10; a*b<=16; minimum 3*a^2+3*b^2+1",
            "205",
        ),
        ("Model integer x; x>=-3; minimum x/4", "-3/4"),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap());
    }
}
