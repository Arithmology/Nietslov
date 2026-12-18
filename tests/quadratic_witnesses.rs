use nietslov::{
    api, execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, expected: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(json!(c.answer)["value"], expected);
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none(), "{q}");
    c
}

#[test]
fn one_root_is_shared_across_the_whole_model() {
    let req = &api::specification("construct").unwrap()["quadratic_example"];
    let result = execute(req).unwrap();
    let c = solved(req["problem"].as_str().unwrap(), "487");
    assert_eq!(json!(c), result["certificate"]);
    assert_eq!(json!(c)["projection"]["quadratic"]["square"], "5");
    let rational = solved("Model real x; x^2=9; find x^4", "81");
    assert!(rational.projection.unwrap().quadratic.is_none());
    solved("Model real x,y,z; x+y=4; y-z=2; z^2=3; find x*y", "1");
    solved("Model real t; 2*t^2-3*t=1; find (4*t-3)^2", "17");
}

#[test]
fn no_real_extension_without_the_domain_or_a_consistent_witness() {
    for s in [
        "Model integer t; t^2=3; find t^4",
        "Determine t^4 given t^2=3",
        "Image t^4 given t^2=3",
        "Model real x; x^2+2=0; find x^4",
        "Model real x; x^2=5; x^2=4; find x^2",
        "Model real x; x^2=5; x>7; find x^2",
        "Model real a,b; a+b=7; a*b=11; find a",
        "Model real x; x^2=7; x^3=0; find x^4",
    ] {
        assert!(discover(s, DEFAULT_BUDGET).certificate.is_none(), "{s}");
    }
}

#[test]
fn replay_binds_the_point_the_equations_and_the_domain() {
    let c = solved("Model real a,b; a+b=7; a*b=11; find a^4+b^4", "487");
    for (field, v) in [
        ("/projection/quadratic/square", json!("-5")),
        ("/projection/quadratic/square", json!("1/3")),
        ("/projection/quadratic/square", json!("5) --")),
        ("/projection/quadratic/coordinates/0/0", json!("0")),
        ("/projection/quadratic/coordinates/0/1", json!("0/0")),
        ("/projection/quadratic/coordinates", json!([])),
        ("/projection/quadratic", json!(null)),
        ("/answer/example/a", json!("1")),
        ("/answer/value", json!("486")),
        ("/problem", json!("Determine a^4+b^4 given a+b=7; a*b=11")),
        (
            "/problem",
            json!("Model integer a,b; a+b=7; a*b=11; find a^4+b^4"),
        ),
    ] {
        let mut bad = json!(c);
        *bad.pointer_mut(field).unwrap() = v;
        let fake: Certificate = serde_json::from_value(bad).unwrap();
        assert!(!fake.verify(), "{field}");
        assert!(fake.lean_source().is_err(), "{field}");
    }
    let mut same = json!(c);
    // Keep the displayed point and certificate synchronized while breaking
    // the original equations by switching the sign of only one coordinate.
    same["answer"]["example"]["a"] = same["answer"]["example"]["b"].clone();
    same["projection"]["quadratic"]["coordinates"][0] =
        same["projection"]["quadratic"]["coordinates"][1].clone();
    let fake: Certificate = serde_json::from_value(same).unwrap();
    assert!(!fake.verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_existence_and_the_projection() {
    for (q, v) in [
        ("Model real a,b; a+b=7; a*b=11; find a^4+b^4", "487"),
        ("Model real x,y,z; x+y=4; y-z=2; z^2=3; find x*y", "1"),
        ("Model real p,q; 3*p-q=5; q^2=6; find (p-5/3)^2", "2/3"),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap(), "{q}");
    }
}
