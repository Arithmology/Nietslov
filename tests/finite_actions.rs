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
    let limits = Resources::with_work(1_000_000);
    let result = d.discover_with_resources(limits).unwrap();
    let mut c = result.certificate().unwrap();
    assert_eq!(
        c.proof.answer,
        Answer::Count {
            count: answer.into()
        }
    );
    let exact = Resources::with_work(result.result.work);
    assert!(c.verify_against(&d, Some(exact)).unwrap());
    let short = Resources::with_work(exact.work - 1);
    assert!(c.verify_against(&d, Some(short)).is_err());
    assert!(d
        .discover_with_resources(short)
        .unwrap()
        .certificate()
        .is_none());
    c.proof.answer = Answer::Count { count: "-1".into() };
    assert!(!c.verify_against(&d, Some(limits)).unwrap());
}

#[test]
fn disconnected_components_and_complements() {
    // A union of cycles on seven vertices has sizes 7 or 3+4.
    let pairs = json!({"families":{"subsets":{"of":7,"size":2}}});
    run(
        json!({"domain":pairs,"constraints":[{"degree":2}],"quotient":["vertices"]}),
        "2",
    );
    run(
        json!({"domain":pairs,"constraints":[{"degree":2},"connected"]}),
        "360",
    );
    // Each of the four singleton complements is a triple. To cover
    // all four points at least two of these triples must be selected.
    let triples = json!({"families":{"subsets":{"of":4,"size":3}}});
    run(json!({"domain":triples,"constraints":["spanning"]}), "11");
    run(
        json!({"domain":triples,"constraints":["spanning"],"quotient":["vertices"]}),
        "3",
    );
    let arcs = json!({"families":{"injections":{"into":3,"length":2}}});
    run(
        json!({"domain":arcs,"constraints":["strongly_connected"]}),
        "18",
    );
    run(
        json!({"domain":arcs,"constraints":["strongly_connected"],"quotient":["vertices"]}),
        "5",
    );
}

#[test]
fn valencies_and_product_actions() {
    // The two directed triangles are reversals of one another.
    let orientation = json!({"orientations":{"subsets":{"of":3,"size":2}}});
    run(
        json!({"domain":orientation,"constraints":[{"outdegree":1}]}),
        "2",
    );
    run(json!({"domain":orientation,"quotient":["vertices"]}), "2");
    let matrix = json!({"families":{"product":[4,4]}});
    // Every component of a 2-regular bipartite graph is an even cycle.
    for group in [json!(["factors"]), json!(["exchange", "factors"])] {
        run(
            json!({"domain":matrix,"constraints":[{"degree":2}],"quotient":group}),
            "2",
        );
        run(
            json!({"domain":matrix,"constraints":["connected",{"degree":2}],"quotient":group}),
            "1",
        );
    }
    run(
        json!({"domain":{"functions":{"domain":{"product":[2,2]},"codomain":3}},"quotient":["values"]}),
        "14",
    );
}

#[test]
fn every_predicate_and_the_input_are_bound() {
    let pairs = json!({"families":{"subsets":{"of":4,"size":2}}});
    let d = declaration(json!({"domain":pairs,"constraints":["spanning","even_degree"]}));
    let same =
        declaration(json!({"domain":pairs,"constraints":["even_degree","spanning","spanning"]}));
    assert_eq!(d.compile().unwrap(), same.compile().unwrap());
    let mut c = d.discover(10000).unwrap().certificate().unwrap();
    assert!(!c.verify_against(&same, None).unwrap());
    c.proof.depth = 1;
    assert!(!c.verify_against(&d, None).unwrap());
    for bad in [
        json!({"domain":pairs,"constraints":["strongly_connected"]}),
        json!({"domain":pairs,"quotient":["exchange"]}),
        json!({"domain":pairs,"constraints":[{"degree":1},{"degree":2}]}),
    ] {
        assert!(declaration(bad).compile().is_err());
    }
    let mut extra = d.clone();
    extra
        .constraints
        .push(nietslov::manifest::Constraint::Formula("1=0".into()));
    assert!(extra.compile().is_err());
}

#[test]
fn no_table_does_not_prove_zero() {
    let d = declaration(
        json!({"domain":{"families":{"subsets":{"of":5,"size":2}}},"constraints":[{"degree":2}]}),
    );
    let c = d.discover(10000).unwrap().certificate().unwrap();
    let limits = Resources {
        table_bytes: 0,
        ..Default::default()
    };
    let result = d.discover_with_resources(limits).unwrap().result;
    assert!(result.certificate.is_none());
    assert_eq!(result.reason.as_deref(), Some("table budget exhausted"));
    assert!(c.verify_against(&d, Some(limits)).is_err());
}
