use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};

fn cyclic(n: usize, d: Value, kind: &str) -> Manifest {
    Manifest::from_value(&json!({"version":1,"goal":{"measure":{
        "domain":{"vertex_sets":{"cayley":{"cyclic":n,"differences":d}}},
        "constraints":[kind],"maximum":"size"}}}))
    .unwrap()
}
fn check(input: &Manifest, v: usize) {
    let r = input.discover(1_000_000).unwrap();
    let mut c = r.certificate().unwrap();
    assert!(matches!(&c.proof.answer,Answer::Value{value} if *value==v.to_string()));
    assert!(c
        .verify_against(input, Some(Resources::with_work(r.result.work)))
        .unwrap());
    let short = Resources::with_work(r.result.work - 1);
    assert!(input
        .discover_with_resources(short)
        .unwrap()
        .certificate()
        .is_none());
    assert!(c.verify_against(input, Some(short)).is_err());
    c.proof.answer = Answer::Value {
        value: (v + 1).to_string(),
    };
    assert!(!c
        .verify_against(input, Some(Resources::with_work(r.result.work)))
        .unwrap());
}
#[test]
fn edge_orbits_are_proved_on_the_full_relation() {
    check(&cyclic(12, json!([1, -1, 4, 8]), "clique"), 3);
    check(&cyclic(5, json!("nonzero_squares"), "clique"), 2);
    check(&cyclic(9, json!([1, 8]), "independent"), 4);
    check(&cyclic(70, json!([]), "independent"), 70);
    check(&cyclic(7, json!([]), "clique"), 1);
    for d in [json!([1]), json!([0]), json!("nonzero_squares")] {
        assert!(cyclic(7, d, "clique").compile().is_err());
    }
}
#[test]
fn interval_optima_hold_at_their_exact_budget() {
    let n = 18;
    let s = (1..=n - 2)
        .map(|i| format!("x({})+x({})+x({})<=2", i + 1, i + 2, i))
        .collect::<Vec<_>>();
    let mut input = json!({"version":1,"given":{"I":format!("1..{n}")},"unknowns":{"x":{"type":"function","from":"I","to":"0..1"}},"constraints":s,"goal":{"maximum":"sum(i in I: x(i))"}});
    check(&Manifest::from_value(&input).unwrap(), 12);
    input["constraints"].as_array_mut().unwrap().remove(0);
    check(&Manifest::from_value(&input).unwrap(), 13);
}
