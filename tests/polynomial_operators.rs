use nietslov::{
    api, execute, lean,
    operator::{discover, Certificate, Problem},
};
use serde_json::{json, Value};

fn example() -> Value {
    api::specification("construct").unwrap()["operator_example"].clone()
}

#[test]
fn infer_the_space_from_the_operator_and_check_the_certificate_without_search() {
    let request = example();
    let p: Problem = serde_json::from_value(request["problem"].clone()).unwrap();
    let d = discover(&p, usize::MAX).unwrap();
    assert!(discover(&p, d.work - 1).unwrap().certificate.is_none());
    let c = discover(&p, d.work).unwrap().certificate.unwrap();
    assert!(c.verify());
    assert_eq!(c.answer.coefficients, ["1", "2/3", "-2", "1"]);
    assert_eq!(c.answer.value, "107/3");
    assert_eq!(c.order, 1);
    let response = execute(&request).unwrap();
    assert_eq!(response["certificate"], json!(c));
    assert_eq!(response["answer"], json!(c.answer));
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":c})).unwrap()["valid"],
        true
    );
    for (field, change) in [
        ("/order", json!(0)),
        ("/answer/coefficients/1", json!("1")),
        ("/answer/coefficients/0", json!("1/0")),
        ("/answer/value", json!("36")),
        ("/weights/1", json!("0")),
        ("/weights", json!([])),
        ("/problem/operator/0/shift", json!("3")),
        ("/problem/operator/0/weight", json!("1; admit")),
        ("/problem/operator/2/derivative", json!(2)),
        ("/problem/given/0/value", json!("2")),
        ("/problem/find/0/shift", json!("5")),
        ("/problem/rhs/2", json!("8")),
    ] {
        let mut bad = json!(c);
        *bad.pointer_mut(field).unwrap() = change;
        let fake: Certificate = serde_json::from_value(bad).unwrap();
        assert!(!fake.verify(), "{field}");
        assert!(fake.lean_source().is_err(), "{field}");
    }
}

#[test]
fn an_observation_can_be_fixed_when_the_polynomial_is_not() {
    let mut r = example();
    r["problem"] = json!({"operator":[{"weight":"1","derivative":2}],"rhs":["6","0","0"],
    "find":[{"weight":"1","derivative":1,"shift":"2"},{"weight":"-1","derivative":1}]});
    let result = execute(&r).unwrap();
    assert_eq!(result["answer"]["value"], "12");
    assert_eq!(result["certificate"]["order"], 2);
    r["problem"]["find"][1]["weight"] = json!("0");
    assert_eq!(
        execute(&r).unwrap()["reason"],
        "observation varies across solutions"
    );
    r["problem"]["given"] = json!([{"terms":[{"weight":"1","derivative":1}],"value":"-3"}]);
    assert_eq!(execute(&r).unwrap()["answer"]["value"], "9");
    r["problem"]["given"]
        .as_array_mut()
        .unwrap()
        .push(json!({"terms":[{"weight":"1","derivative":1,"shift":"2"}],"value":"8"}));
    assert_eq!(execute(&r).unwrap()["reason"], "inconsistent conditions");
}

#[test]
fn no_unproved_truncation_or_silent_extra_assumptions() {
    for (field, value) in [
        ("degree", json!(3)),
        ("operator", json!([])),
        ("rhs", json!(["1/0"])),
        ("find", json!([{"weight":"1","derivative":13}])),
        ("given", json!([{"terms":[],"value":"0"}])),
    ] {
        let mut r = example();
        r["problem"][field] = value;
        assert!(execute(&r).is_err(), "{field}");
    }
    let mut r = example();
    r["problem"]["operator"] = json!([{"weight":"1","derivative":12}]);
    assert_eq!(execute(&r).unwrap()["status"], "unknown");
    r["problem"]["operator"] = json!([{"weight":"1"},{"weight":"-1"}]);
    assert_eq!(execute(&r).unwrap()["status"], "unknown");
}

#[test]
#[ignore = "requires the pinned Lean toolchain"]
fn lean_proves_finite_support_bound_and_observation() {
    for p in [
        example()["problem"].clone(),
        json!({"operator":[{"weight":"1","derivative":2}],"rhs":["0","0","0"],"find":[{"weight":"1","derivative":3}]}),
        json!({"operator":[{"weight":"1","derivative":1}],"rhs":["1","0"],"find":[{"weight":"1","shift":"2"},{"weight":"-1"}]}),
    ] {
        let problem = serde_json::from_value(p).unwrap();
        let c = discover(&problem, 1000).unwrap().certificate.unwrap();
        assert!(lean::verify_operator(&c).unwrap());
    }
}

#[test]
fn retain_full_support_but_factor_only_visible_columns() {
    let mut p: Problem = serde_json::from_value(json!({
        "operator":[{"weight":"1","derivative":11}],"rhs":["2","4","5"],
        "find":[{"weight":"1","derivative":11,"shift":"2"}]
    }))
    .unwrap();
    let d = discover(&p, 1000).unwrap();
    let mut c = d.certificate.unwrap();
    assert_eq!(c.answer.value, "30");
    assert_eq!(c.answer.coefficients.len(), 14);
    assert!(c.verify());
    assert!(discover(&p, d.work - 1).unwrap().certificate.is_none());
    c.answer.coefficients[13] = "0".into();
    assert!(!c.verify());
    p.find[0].derivative = 10;
    assert!(discover(&p, 1000).unwrap().certificate.is_none());
}

#[test]
fn a_zero_observation_still_respects_the_budget() {
    let p: Problem = serde_json::from_value(json!({
        "operator":[{"weight":"1","derivative":3}],"rhs":["0"],
        "find":[{"weight":"1","derivative":3}]
    }))
    .unwrap();
    assert!(discover(&p, 0).unwrap().certificate.is_none());
    let c = discover(&p, 1).unwrap().certificate.unwrap();
    assert!(c.verify());
    assert_eq!(c.answer.value, "0");
}
