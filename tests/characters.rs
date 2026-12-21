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

#[test]
fn determinant_projection_and_orbit_completion() {
    let invariant = |a: Value| json!({"dimension":{"invariants":a}});
    // Standard and rank-one highest-weight descriptions agree.
    for ir in [
        json!({"standard":{"sl":2}}),
        json!({"irreducible":{"group":"A1","dimension":2}}),
    ] {
        test(
            invariant(json!({"tensor_power":{"degree":8,"of":ir}})),
            "14",
        );
    }
    test(
        invariant(
            json!({"tensor_power":{"degree":3,"of":{"irreducible":{"group":"G2","dimension":7}}}}),
        ),
        "1",
    );
    test(
        invariant(json!({"free_lie":{"degree":2,"of":{"standard":{"sl":2}}}})),
        "1",
    );
    test(
        invariant(
            json!({"homogeneous_functions":{"degree":6,"of":{"homogeneous_functions":{"degree":4,"of":{"standard":{"sl":2}}}}}}),
        ),
        "2",
    );
    let ambiguous = decl(invariant(
        json!({"tensor_power":{"degree":3,"of":{"irreducible":{"group":"A2","dimension":3}}}}),
    ));
    assert!(ambiguous.discover(10000).unwrap().certificate().is_none());
}

#[test]
fn flags_tensor_and_subsequences() {
    test(
        json!({"domain":{"grassmannian":[2,4]},"constraints":vec![json!({"general_flag":[1]});4]}),
        "2",
    );
    test(
        json!({"domain":{"grassmannian":[3,6]},"constraints":vec![json!({"general_flag":[1]});9]}),
        "42",
    );
    test(
        json!({"multiplicity":{"of":{"specht":[2,2]},"in_tensor":[{"specht":[3,1]},{"specht":[3,1]}]}}),
        "1",
    );
    test(
        json!({"domain":{"permutations":3},"probability":{"all":[{"longest_increasing_at_most":2},{"longest_decreasing_at_most":2}]}}),
        "2/3",
    );
}
#[test]
fn transitive_counts_do_not_divide_by_conjugation() {
    for (cycles, expected) in [
        (json!([[1, 2, 3]]), "3"),
        (json!([[3, 2, 1]]), "3"),
        (json!([]), "0"),
    ] {
        test(
            json!({"domain":{"words":{"alphabet":{"transpositions":3},"length":2}},"constraints":["transitive",{"product":{"cycles":cycles}}]}),
            expected,
        );
    }
    test(
        json!({"domain":{"words":{"alphabet":{"transpositions":3},"length":2}},"constraints":[{"product":{"cycles":[]}}]}),
        "3",
    );
    test(
        json!({"domain":{"words":{"alphabet":{"transpositions":3},"length":4}},"constraints":["transitive",{"product":{"cycles":[]}}]}),
        "24",
    );
}
#[test]
fn rejection_is_distinct_from_zero() {
    for bad in [
        json!({"domain":{"grassmannian":[2,5]},"constraints":[{"general_flag":[3,2]}]}),
        json!({"domain":{"words":{"alphabet":{"transpositions":4},"length":4}},"constraints":[{"product":{"cycles":[[1,4],[4,2]]}}]}),
        json!({"multiplicity":{"of":{"specht":[1,2]},"in_tensor":[{"specht":[3]}]}}),
    ] {
        assert!(decl(bad).compile().is_err());
    }
    let x = json!({"dimension":{"invariants":{"tensor_power":{"degree":4,"of":{"standard":{"sl":3}}}}},"unmodeled":true});
    assert!(Manifest::from_value(&json!({"version":1,"goal":{"measure":x}})).is_err());
    let d = decl(
        json!({"domain":{"permutations":4},"probability":{"all":[{"longest_increasing_at_most":3}]}}),
    );
    let resources = Resources {
        table_bytes: 0,
        ..Resources::default()
    };
    assert!(d
        .discover_with_resources(resources)
        .unwrap()
        .certificate()
        .is_none());
}
