use nietslov::{
    api, execute,
    goal::{partition_proof, PartitionScope::*, DEFAULT_BUDGET},
};
use serde_json::json;

fn example() -> &'static str {
    api::specification("partition_proof").unwrap()["example"]["problem"]
        .as_str()
        .unwrap()
}

#[test]
fn separate_claims_and_reject_tampering() {
    let q = example();
    let a = partition_proof(q, Algorithm, 0).unwrap();
    assert!(a.count.is_none() && a.subtotal.is_none());
    let mut b = partition_proof(q, FirstPair, DEFAULT_BUDGET).unwrap();
    assert_eq!(b.subtotal.as_deref(), Some("4"));
    assert!(b.count.is_none());
    b.scope = Count;
    assert!(!b.verify().unwrap());
    b.scope = FirstPair;
    b.partitions.as_mut().unwrap()[0][0][0] = 42;
    assert!(!b.verify().unwrap());
    let mut c = partition_proof(q, Count, DEFAULT_BUDGET).unwrap();
    assert_eq!(c.count.as_deref(), Some("8"));
    assert!(c.subtotal.is_none());
    c.count = Some("9".into());
    assert!(!c.verify().unwrap());
    c.count = Some("8".into());
    c.source.push_str("invalid");
    assert!(!c.verify().unwrap());
}

#[test]
fn respect_budgets_and_complete_input() {
    let q = example();
    for scope in [FirstPair, Count] {
        assert_eq!(
            partition_proof(q, scope, 0).unwrap_err(),
            "budget exhausted"
        );
        assert!(partition_proof(&q.replace("a+b+c", "a+b+b"), scope, DEFAULT_BUDGET).is_err());
    }
    let one = "Space draw a,b,c,d from -2..1; let t=a+b; where c+d=t; count";
    assert!(partition_proof(one, FirstPair, DEFAULT_BUDGET).is_err());
    assert_eq!(
        partition_proof(one, Count, DEFAULT_BUDGET)
            .unwrap()
            .count
            .as_deref(),
        Some("8")
    );
    assert!(execute(&json!({"operation":"partition_proof","problem":q,"scope":"all"})).is_err());
    let a = execute(&json!({"operation":"partition_proof","problem":q})).unwrap();
    assert_eq!(a["scope"], "algorithm");
    for k in [
        "count",
        "subtotal",
        "count_verified",
        "subtotal_verified",
        "algorithm_verified",
        "valid",
    ] {
        assert!(a.get(k).is_none());
    }
}

#[test]
#[ignore = "requires Lean 4.37.1"]
fn proofs_are_bound_to_the_claim() {
    for (scope, key) in [
        ("algorithm", "algorithm_verified"),
        ("first_pair", "subtotal_verified"),
        ("count", "count_verified"),
    ] {
        let a = execute(
            &json!({"operation":"partition_proof","problem":example(),"scope":scope,"check":true}),
        )
        .unwrap();
        assert_eq!(a[key], true);
        assert_eq!(a.get("count_verified").is_some(), scope == "count");
        assert!(a.get("valid").is_none());
    }
}
