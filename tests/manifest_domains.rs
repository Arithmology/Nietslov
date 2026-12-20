use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::{json, Value};

fn check(input: Value, expected: &str) -> String {
    let m = Manifest::parse(&input.to_string()).unwrap();
    let result = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = result.certificate().expect("proof");
    assert!(c.verify_against(&m, None).unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
    let reply = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    let a = &reply["answer"];
    assert_eq!(a.get("count").unwrap_or(&a["value"]), expected);
    c.proof.problem.push_str(" & 1=1");
    assert!(!c.verify_against(&m, None).unwrap());
    result.compiled
}

#[test]
fn propagate_through_cells_and_keep_the_original_measure() {
    let input = json!({"version":1,"unknowns":{"f":{"type":"function","from":"1..3","to":"integer"}},
        "constraints":["f(3)<4","-1<f(1)",{"forall":{"j":"1..2"},"require":"f(j)<=f(j+1)"}],
        "goal":{"probability":"f(3)<=1"}});
    // 20 weakly increasing triples with entries in 0..3, four in 0..1.
    let text = check(input, "1/5");
    assert!(text.contains("v0 in 0..3") && text.contains("v2<4"));
    check(
        json!({"version":1,"unknowns":{"left":"integer","right":"natural"},
        "constraints":["left=right","left<5"],"goal":{"sum":"left+right"}}),
        "20",
    );
    check(
        json!({"version":1,"unknowns":{"b":"positive_integer","a":"positive_integer"},"constraints":["7>=b","b>a","a+b=8"],"goal":{"count":"all"}}),
        "3",
    );
    check(
        json!({"version":1,"unknowns":{"s":"integer","t":"integer"},"constraints":["-2<=s","s<t","t<=2","s!=0"],"goal":{"count":"all"}}),
        "8",
    );
}

#[test]
fn never_clip_an_unbounded_axis_or_use_the_event_as_a_condition() {
    for facts in [
        vec!["x>=-2", "y>=x"],
        vec!["x<y", "y<=5"],
        vec!["x<=y", "y<x", "x>=0"],
        vec!["x>=0", "x!=y", "y<=2"],
        vec!["x<=y", "y>0", "y<5"],
        vec!["x>=0", "x<=y", "y<9223372036854775807"],
    ] {
        let q = json!({"version":1,"unknowns":{"x":"integer","y":"integer"},"constraints":facts,"goal":{"probability":"y<=9"}});
        assert!(Manifest::parse(&q.to_string()).unwrap().compile().is_err());
    }
}
#[test]
fn reflect_only_signed_divisibility_and_parity_inputs() {
    let draw = check(
        json!({"version":1,"unknowns":{"x":{"type":"function","from":"1..2","to":"-2..2"}},"constraints":["mod(abs(sum(i in 1..2: x(i))),2)=1"],"goal":{"expectation":"sum(i in 1..2: x(i))"}}),
        "0",
    );
    assert!(draw.contains("mod(abs("));
    let subset = check(
        json!({"version":1,"unknowns":{"x":{"type":"function","from":"1..2","to":[-6,-3,-1],"sampling":"pick"}},"constraints":["mod(product(i in 1..2: x(i)),3)=0"],"goal":{"count":"x"}}),
        "3",
    );
    assert!(!subset.contains("abs("));
    // Among the 24 odd-sum draws, six permute the three odd labels.
    let sorted = check(
        json!({"version":1,"unknowns":{"x":{"type":"function","from":"1..3","to":"-1..3","sampling":"draw"}},"constraints":["mod(sum(i in 1..3: x(i)),2)=1"],"goal":{"probability":"mod(abs(product(i in 1..3: x(i))),2)=0"}}),
        "3/4",
    );
    assert!(sorted.contains("mod((("));
}
