use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::json;
use std::num::NonZeroUsize;

fn graph(edges: Vec<[usize; 2]>) -> Manifest {
    Manifest::from_value(&json!({"version":1,"goal":{"measure":{
        "domain":{"edge_sets":{"vertices":22,"edges":edges}},
        "constraints":["connected",{"degree":2}]
    }}}))
    .unwrap()
}

fn ladder() -> Vec<[usize; 2]> {
    let mut edges = vec![];
    let order = [2, 1, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    for pair in order.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        edges.extend([[a, b], [23 - a, 23 - b]]);
    }
    for i in [2, 3, 8, 11] {
        edges.push([i, 23 - i]);
    }
    edges
}
#[test]
fn exact_budget_and_binding_survive_parallel_join() {
    let edges = ladder();
    let m = graph(edges.clone());
    let mut prior = None;
    for workers in [1, 3] {
        let mut r = Resources::with_work(1_000_000);
        r.workers = NonZeroUsize::new(workers);
        let d = m.discover_with_resources(r).unwrap();
        let mut proof = d.certificate().unwrap();
        assert_eq!(proof.proof.answer, Answer::Count { count: "1".into() });
        let work = d.result.work;
        assert_eq!(*prior.get_or_insert(work), work);
        r.work = work;
        assert!(proof.verify_against(&m, Some(r)).unwrap());
        r.work -= 1;
        assert!(proof.verify_against(&m, Some(r)).is_err());
        assert!(m
            .discover_with_resources(r)
            .unwrap()
            .certificate()
            .is_none());
        r.work += 1;
        let mut changed = edges.clone();
        changed.pop();
        assert!(!proof
            .verify_against(&graph(changed), Some(r))
            .unwrap_or(false));
        proof.proof.answer = Answer::Count { count: "0".into() };
        assert!(!proof.verify_against(&m, Some(r)).unwrap());
    }
}
#[test]
fn exhausted_table_is_not_a_proof_of_disconnection() {
    let mut r = Resources::with_work(1_000_000);
    r.table_bytes = 1;
    assert!(graph(ladder())
        .discover_with_resources(r)
        .unwrap()
        .certificate()
        .is_none());
}
#[test]
fn cycles_on_both_sides_cannot_close_early() {
    let mut edges = ladder();
    edges.truncate(20);
    edges.extend([[2, 11], [21, 12], [2, 21]]);
    let m = graph(edges);
    let mut r = Resources::with_work(1_000_000);
    let d = m.discover_with_resources(r).unwrap();
    let proof = d.certificate().unwrap();
    assert_eq!(proof.proof.answer, Answer::Count { count: "0".into() });
    r.work = d.result.work;
    assert!(proof.verify_against(&m, Some(r)).unwrap());
}
