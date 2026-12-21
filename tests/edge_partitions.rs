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

fn parts(base: Value, kind: Value) -> Value {
    json!({"domain":{"partitions":base},"constraints":[{"every_part":kind}]})
}
#[test]
fn edge_decompositions_keep_labels_and_isolates() {
    let graph = json!({"vertices":4,"edges":[[3,1],[4,2],[3,4],[2,1]]});
    test(parts(graph.clone(), json!({"degree":1})), "1");
    test(parts(graph, json!({"clique":3})), "0");
    for (n, result) in [(6, "6"), (7, "0"), (8, "6240")] {
        test(
            parts(json!({"subsets":{"of":n,"size":2}}), json!({"degree":1})),
            result,
        );
    }
    let g = json!({"vertices":4,"edges":[[3,1],[1,2],[2,3]]});
    test(parts(g.clone(), json!({"degree":1})), "0");
    test(parts(g, json!({"clique":3})), "1");
}
fn family(n: u8) -> Value {
    json!({"domain":{"families":{"subsets":{"of":n,"size":3}}},"constraints":[{"codegree":{"order":2,"value":1}}]})
}
#[test]
fn every_pair_once_is_equivalent_to_a_triangle_partition() {
    for (n, v) in [(7, "30"), (8, "0"), (9, "840"), (13, "1197504000")] {
        test(family(n), v);
        test(
            parts(json!({"subsets":{"of":n,"size":2}}), json!({"clique":3})),
            v,
        );
    }
}
#[test]
fn unsupported_shapes_and_short_tables() {
    let mut invalid = family(7);
    invalid["constraints"][0]["codegree"]["value"] = json!(2);
    assert!(decl(invalid).compile().is_err());
    for e in [[1, 1], [0, 2], [1, 6]] {
        assert!(decl(parts(
            json!({"vertices":5,"edges":[e]}),
            json!({"degree":1})
        ))
        .compile()
        .is_err());
    }
    let mut limits = Resources::with_work(1_000_000);
    limits.table_bytes = 1;
    assert!(decl(family(7))
        .discover_with_resources(limits)
        .unwrap()
        .certificate()
        .is_none());
}
