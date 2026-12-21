use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};
fn decl(m: Value) -> Manifest {
    Manifest::from_value(&json!({"version":1,"goal":{"measure":m}})).unwrap()
}
fn test(m: Value, target: &str) {
    let input = decl(m);
    let r = input.discover(1_000_000).unwrap();
    let mut c = r.certificate().unwrap();
    let answer = match &c.proof.answer {
        Answer::Value { value } => value,
        Answer::Count { count } => count,
        _ => panic!(),
    };
    assert_eq!(answer, target);
    assert!(c
        .verify_against(&input, Some(Resources::with_work(r.result.work)))
        .unwrap());
    let short = Resources::with_work(r.result.work - 1);
    assert!(c.verify_against(&input, Some(short)).is_err());
    assert!(input
        .discover_with_resources(short)
        .unwrap()
        .certificate()
        .is_none());
    c.proof.answer = Answer::Count { count: "-1".into() };
    assert!(!c.verify_against(&input, None).unwrap());
}

fn ideals(d: usize, n: usize) -> Value {
    json!({"domain":{"ideals":{"product":vec!["natural";d]}},"constraints":[{"size":n}]})
}
#[test]
fn empty_through_transposed_floors() {
    for d in 1..=4 {
        test(ideals(d, 0), "1");
        test(ideals(d, 2), &d.to_string());
    }
    test(ideals(2, 15), "176");
    test(ideals(3, 10), "500");
    test(ideals(4, 8), "684");
}
#[test]
fn require_exact_domain_and_resource_limits() {
    for d in [0, 5] {
        assert!(decl(ideals(d, 8)).compile().is_err());
    }
    let mut invalid = ideals(3, 8);
    invalid["constraints"][0]["extra"] = json!(true);
    assert!(Manifest::from_value(&json!({"version":1,"goal":{"measure":invalid}})).is_err());
    let mut limits = Resources::with_work(1_000_000);
    limits.table_bytes = 16;
    for d in 2..=4 {
        assert!(decl(ideals(d, 12))
            .discover_with_resources(limits)
            .unwrap()
            .certificate()
            .is_none());
    }
}
