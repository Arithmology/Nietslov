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

fn order(n: usize, formula: &str) -> Value {
    json!({"domain":{"permutations":n},"constraints":[{"forall":"a < b < c","require":formula}]})
}
#[test]
fn proportional_rules_and_overlapping_translates() {
    test(order(3, "p(c)!=3"), "4");
    // All but the first two positions are forbidden for value two.
    test(order(6, "2*p(c)-3!=1"), "240");
    for rule in [
        "p(a)+p(b)!=p(c)",
        "2*p(c)-p(a)!=p(a)+2*p(b)",
        "p(c)/2!=(p(b)+p(a))/2",
    ] {
        test(order(3, rule), "4");
    }
    test(order(4, "0!=0"), "0");
    test(order(2, "0!=0"), "2");
    let mut m = order(4, "p(b)!=2");
    m["constraints"]
        .as_array_mut()
        .unwrap()
        .push(json!({"forall":"j<k<l","require":"p(k)!=3"}));
    test(m, "4");
}
#[test]
fn malformed_or_unproved_rules_fail_closed() {
    for s in [
        "p(a)!=p(a)+x",
        "p(a)!=p(d)",
        "p(b)*p(c)!=1",
        "p(b)=3",
        "p(a)!=p(b)!=p(c)",
        "Y!=0",
    ] {
        assert!(decl(order(5, s)).compile().is_err(), "{s}");
    }
    let input = decl(order(7, "p(b)!=p(c)+p(a)"));
    let mut limits = Resources::with_work(1_000_000);
    limits.table_bytes = 1;
    assert!(input
        .discover_with_resources(limits)
        .unwrap()
        .certificate()
        .is_none());
}
#[test]
fn boundary_joins_reject_premature_cycles() {
    for (n, v) in [(2, "1"), (4, "2"), (6, "8"), (8, "42"), (10, "262")] {
        let p = json!({"perfect_matchings":{"subsets":{"of":n,"size":2}}});
        test(
            json!({"domain":{"product":[p,p]},"constraints":["connected_union","noncrossing_each"]}),
            v,
        );
    }
}
#[test]
fn bars_in_every_orientation() {
    for (dims, rod, v) in [
        ([1, 2, 4], 2, "5"),
        ([2, 2, 2], 2, "9"),
        ([3, 3, 3], 3, "21"),
        ([2, 3, 2], 2, "32"),
    ] {
        test(
            json!({"domain":{"tilings":{"box":dims,"tiles":[[1,rod,1]],"permutations":true}}}),
            v,
        );
    }
}
