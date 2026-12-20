use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::{json, Value};

fn check(m: Value, value: &str) -> Value {
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    assert_eq!(a["answer"]["value"], value, "{m}");
    let cert = &a["certificate"];
    let valid = |q: &Value| {
        execute(&json!({"operation":"verify","manifest":q,"certificate":cert,"verifier":"native"}))
            .unwrap()["valid"]
            == true
    };
    assert!(valid(&m));
    assert!(!valid(&json!({"version":1,"goal":{"evaluate":"2"}})));
    let input = Manifest::parse(&m.to_string()).unwrap();
    assert!(input.discover(0).unwrap().certificate().is_none());
    assert_eq!(
        input.discover(DEFAULT_BUDGET).unwrap().result.work,
        a["work"].as_u64().unwrap() as usize
    );
    a
}
#[test]
fn membership_is_conjunctive_and_the_condition_fixes_the_denominator() {
    let input = json!({"version":1,"given":{"blue":1,"red":2},
        "unknowns":{"f":{"type":"function","from":"1..2","to":[1,2,1,1],"sampling":"draw"}},
        "constraints":["contains_all(f,blue)"],"goal":{"probability":"contains_all(f,red,blue)"}});
    check(input, "1/2");
    for invalid in [
        "contains_all(f)",
        "contains_all(f,missing)",
        "contains_all(f,1) or f(1)=0",
        "contains_all(blue,1)",
    ] {
        let q = json!({"version":1,"unknowns":{"f":{"type":"function","from":"1..2","to":"1..5"}},"goal":{"probability":invalid}});
        assert!(Manifest::parse(&q.to_string()).unwrap().compile().is_err());
    }
}
