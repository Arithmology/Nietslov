use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn check(m: &Manifest, expected: &str) {
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let c = d.certificate().expect("expected an exact observation");
    assert!(c.verify_against(m, None).unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    let ans = &a["answer"];
    assert_eq!(ans.get("value").unwrap_or(&ans["count"]), expected);
}

#[test]
fn grouping_does_not_change_the_sum_or_its_limits() {
    let terms = (1..=60)
        .map(|i| format!("(z({i}))"))
        .collect::<Vec<_>>()
        .join("+");
    let model = |s: &str| {
        serde_json::from_value::<Manifest>(json!({"version":1,"unknowns":{"z":{"type":"function","from":"1..60","to":"0..1"}},"goal":{"expectation":s}})).unwrap()
    };
    for expr in [
        terms.clone(),
        format!("({terms})"),
        "sum(i in 1..60: z(i))".into(),
    ] {
        check(&model(&expr), "30");
    }
    for expr in [
        format!("({terms}"),
        format!("({terms})+"),
        format!("({terms}+())"),
        format!("{}z(1){}", "(".repeat(55), ")".repeat(55)),
    ] {
        assert!(model(&expr)
            .discover(DEFAULT_BUDGET)
            .map_or(true, |d| d.certificate().is_none()));
    }
}
