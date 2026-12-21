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
    assert!(!c
        .verify_against(&input, Some(Resources::with_work(r.result.work)))
        .unwrap());
}

fn avoid(n: usize, p: &[i64]) -> Value {
    json!({"domain":{"permutations":n},"constraints":[{"avoids":p}]})
}
#[test]
fn extending_the_trigger_preserves_all_gaps() {
    test(avoid(7, &[8, -3, 0, 9]), "2740");
    for p in [[0, 2, 6, 5, 9], [9, 5, 6, 2, 0], [0, -2, -6, -5, -9]] {
        test(avoid(8, &p), "33325");
    }
    test(avoid(8, &[0, 2, 3, 7, 5, 11]), "39429");
    test(avoid(4, &[1, 2, 3, 6, 5, 7]), "24");
}
#[test]
fn bounds_and_joint_exclusions() {
    test(avoid(6, &[44, 45, 46]), "132");
    test(avoid(3, &[1, 2, 3]), "5");
    let mut m = avoid(6, &[1, 3, 2]);
    m["constraints"]
        .as_array_mut()
        .unwrap()
        .push(json!({"avoids":[2,1,3]}));
    test(m, "32");
    let mut v = avoid(5, &[3, 2, 1]);
    v["constraints"]
        .as_array_mut()
        .unwrap()
        .push(json!({"avoids":[1,2,3]}));
    test(v, "0");
}
#[test]
fn invalid_rank_and_table_stop() {
    assert!(decl(avoid(5, &[1, 1, 2])).compile().is_err());
    let mut limits = Resources::with_work(1_000_000);
    limits.table_bytes = 64;
    let input = decl(avoid(9, &[1, 2, 4, 3, 7]));
    assert!(input
        .discover_with_resources(limits)
        .unwrap()
        .certificate()
        .is_none());
}
