use nietslov::{execute, manifest::Manifest};
use serde_json::{json, Value};

fn check(m: Value, expected: &str) -> Value {
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    let answer = &a["answer"];
    assert_eq!(
        answer.get("count").unwrap_or(&answer["value"]),
        expected,
        "{a}"
    );
    let cert = &a["certificate"];
    let valid = |q: &Value| {
        execute(&json!({"operation":"verify","manifest":q,"certificate":cert,"verifier":"native"}))
            .unwrap()["valid"]
            == true
    };
    assert!(valid(&m));
    assert!(!valid(&json!({"version":1,"goal":{"evaluate":"1"}})));
    let input = Manifest::parse(&m.to_string()).unwrap();
    let work = a["work"].as_u64().unwrap() as usize;
    assert!(input.discover(work - 1).unwrap().certificate().is_none());
    assert_eq!(a["compiled"], input.compile().unwrap());
    a
}

#[test]
fn comparison_lines_keep_argument_order_and_ties() {
    for (rule, want) in [
        ("nondecreasing(b,a,2)", "3"),
        ("strictly_increasing(b,a,2)", "0"),
        ("strictly_decreasing(3,b,a)", "1"),
        ("nonincreasing(b,b,a)", "6"),
    ] {
        check(
            json!({"version":1,"unknowns":{"a":"1..3","b":"1..3"},"constraints":[rule],"goal":{"count":"all"}}),
            want,
        );
    }
    check(
        json!({"version":1,"unknowns":{"f":{"type":"function","from":"1..3","to":"1..4"}},"constraints":["strictly_increasing(f)"],"goal":{"count":"all"}}),
        "4",
    );
    check(
        json!({"version":1,"unknowns":{"nondecreasing":{"type":"function","from":"1..2","to":"1..3"}},"constraints":["nondecreasing(1)=2"],"goal":{"count":"all"}}),
        "3",
    );
}

#[test]
fn rows_and_columns_count_distinct_labeled_positions() {
    // Weakly increasing rows are forced to be constant by three
    // strictly increasing entries per column drawn from three symbols.
    check(
        json!({"version":1,"unknowns":{"A":{"type":"matrix","rows":3,"columns":3,"domain":"0..2","symmetric":false}},"constraints":[{"forall":{"i":"1..3"},"require":"nondecreasing(A(i,1),A(i,2),A(i,3))"},{"forall":{"i":"1..3"},"require":"strictly_increasing(A(1,i),A(2,i),A(3,i))"}],"goal":{"count":"all"}}),
        "1",
    );
    check(
        json!({"version":1,"unknowns":{"A":{"type":"matrix","rows":2,"columns":3,"domain":"1..3","symmetric":false}},"constraints":[{"forall":{"i":"1..2"},"require":"all_different(A(i,1),A(i,2),A(i,3))"},{"forall":{"i":"1..3"},"require":"strictly_increasing(A(1,i),A(2,i))"}],"goal":{"count":"all"}}),
        "0",
    );
    check(
        json!({"version":1,"unknowns":{"A":{"type":"matrix","rows":3,"columns":3,"domain":"-1..1","symmetric":false}},"constraints":[{"forall":{"i":"1..3"},"require":"all_different(A(i,1),A(i,2),A(i,3))"},{"forall":{"i":"1..3"},"require":"all_different(A(1,i),A(2,i),A(3,i))"}],"goal":{"count":"all"}}),
        "12",
    );
}
