use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};

fn declaration(m: Value) -> Manifest {
    Manifest::from_value(&json!({"version":1,"goal":{"measure":m}})).unwrap()
}

fn run(m: Value, answer: &str) {
    let d = declaration(m);
    let r = d.discover(1_000_000).unwrap();
    let mut c = r.certificate().unwrap();
    let v = match &c.proof.answer {
        Answer::Count { count } => count,
        Answer::Value { value } => value,
        _ => panic!(),
    };
    assert_eq!(v, answer);
    assert!(c
        .verify_against(&d, Some(Resources::with_work(r.result.work)))
        .unwrap());
    for budget in [
        Resources::with_work(r.result.work - 1),
        Resources {
            table_bytes: 0,
            ..Resources::default()
        },
    ] {
        assert!(d
            .discover_with_resources(budget)
            .unwrap()
            .certificate()
            .is_none());
        assert!(c.verify_against(&d, Some(budget)).is_err());
    }
    c.proof.answer = Answer::Count { count: "-1".into() };
    assert!(!c.verify_against(&d, None).unwrap());
}

#[test]
fn one_circuit_three_presentations() {
    // A circuit has one connected two-factor. Only the full edge set
    // fails the forest test, and two orientations are cyclic.
    for g in [
        json!({"grid":[2,2]}),
        json!({"vertices":4,"edges":[[3,1],[4,2],[4,1],[3,2],[1,3]]}),
        json!({"grid":[1,4],"absolute_steps":[[0,1],[0,3]]}),
    ] {
        run(
            json!({"domain":{"edge_sets":g},"constraints":["connected",{"degree":2}]}),
            "1",
        );
        run(
            json!({"domain":{"edge_sets":g},"constraints":["acyclic"]}),
            "15",
        );
        run(
            json!({"domain":{"orientations":g},"constraints":["acyclic"]}),
            "14",
        );
        run(
            json!({"domain":{"colorings":{"graph":g,"colors":3}},"constraints":["proper"]}),
            "18",
        );
    }
    let triangle = json!({"compositions":{"parts":3,"total":1},"adjacency":{"l1":2}});
    run(
        json!({"domain":{"orientations":triangle},"constraints":["acyclic"]}),
        "6",
    );
}

#[test]
fn paths_boundaries_and_transposes() {
    for (grid, ends) in [([2, 3], [[2, 3], [1, 1]]), ([3, 2], [[1, 1], [3, 2]])] {
        run(
            json!({"domain":{"paths":{"grid":grid}},"constraints":[{"endpoints":ends},"simple"]}),
            "4",
        );
        run(
            json!({"domain":{"tilings":{"box":grid,"tiles":[[1,1],[2,1]],"permutations":true}}}),
            "22",
        );
    }
    run(
        json!({"domain":{"edge_sets":{"grid":[1,3],"boundary":{"clockwise_from":[[1,1],"north"],"repeat":[0,0,0,1]}}},"constraints":[{"degree":2},"acyclic"]}),
        "1",
    );
    for side in [["west", "east"], ["south", "north"]] {
        run(
            json!({"domain":{"vertex_sets":{"grid":[2,2]}},"probability":{"connected_sides":side}}),
            "7/16",
        );
    }
    run(
        json!({"domain":{"vertex_sets":{"grid":[1,5]}},"probability":{"connected_sides":["north","south"]}}),
        "31/32",
    );
    run(
        json!({"domain":{"vertex_sets":{"grid":[1,5]}},"probability":{"connected_sides":["east","west"]}}),
        "1/32",
    );
}

#[test]
fn reject_unsupported_conditions() {
    for bad in [
        json!({"domain":{"edge_sets":{"grid":[2,3]}},"constraints":["connected"]}),
        json!({"domain":{"paths":{"grid":[3,3]}},"constraints":[{"endpoints":[[1,1],[1,4]]},"simple"]}),
        json!({"domain":{"orientations":{"vertices":3,"edges":[[1,1]]}},"constraints":["acyclic"]}),
        json!({"domain":{"vertex_sets":{"grid":[1,3]}},"probability":{"connected_sides":["north","west"]}}),
        json!({"domain":{"edge_sets":{"grid":[3,4]}},"probability":{"connected_sides":["north","south"]},"constraints":["acyclic"]}),
        json!({"domain":{"edge_sets":{"grid":[2,2]}},"constraints":["acyclic"],"quotient":["vertices"]}),
    ] {
        assert!(declaration(bad).compile().is_err());
    }
}
