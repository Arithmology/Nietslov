use nietslov::{
    execute,
    goal::{Answer, Goal, DEFAULT_BUDGET},
    manifest::Manifest,
};
use serde_json::{json, Value};

fn problem(unknowns: Value, constraints: &[&str]) -> Manifest {
    Manifest::from_value(
        &json!({"version":1,"unknowns":unknowns,"constraints":constraints,
                                "goal":{"impossible":true}}),
    )
    .unwrap()
}

fn check(m: &Manifest, expected: bool) {
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    assert_eq!(d.impossible(), Some(expected), "{}", d.compiled);
    let cert = d.certificate().unwrap();
    assert!(cert.verify_against(m, None).unwrap());
    assert_eq!(m.discover(0).unwrap().impossible(), None);
}

#[test]
fn proofs_and_counterexamples_bind_the_declaration() {
    let xy = json!({"x":"integer","y":"integer"});
    let impossible = problem(xy.clone(), &["x+y=7", "x-y=2"]);
    let possible = problem(xy.clone(), &["x+y=8", "x-y=2"]);
    check(&impossible, true);
    check(&possible, false);
    check(&problem(xy.clone(), &["x=1", "x=2"]), true);
    check(
        &problem(xy.clone(), &["x=0", "y=0", "not (x=0 and y=0)"]),
        true,
    );
    check(
        &problem(xy.clone(), &["x=0", "y=1", "not (x=0 and y=0)"]),
        false,
    );
    check(&problem(xy, &["x*y=1"]), false);

    let mut c = possible
        .discover(DEFAULT_BUDGET)
        .unwrap()
        .certificate()
        .unwrap();
    assert!(!c.verify_against(&impossible, None).unwrap());
    let Answer::Witness { values } = &mut c.proof.answer else {
        panic!()
    };
    assert_eq!(values["x"], "5");
    values.insert("x".into(), "6".into());
    assert!(!c.verify_against(&possible, None).unwrap());
    c.proof.answer = Answer::Empty;
    assert!(!c.verify_against(&possible, None).unwrap());
}

#[test]
fn integer_domains_and_finite_counts() {
    check(&problem(json!({"x":"natural"}), &["x+1=0"]), true);
    check(&problem(json!({"x":"positive_integer"}), &["x=0"]), true);
    check(&problem(json!({"x":"0..3"}), &["x^2=2"]), true);
    check(&problem(json!({"x":[1,2,4]}), &["x^2=4"]), false);
    check(
        &problem(json!({"x":"integer"}), &["x>=-2", "x<=2", "x^2=3"]),
        true,
    );
}

#[test]
fn no_evidence_is_unknown_and_invalid_declarations_fail() {
    let m = problem(json!({"x":"integer"}), &["2*x=1"]);
    let r = execute(&json!({"operation":"manifest","manifest":m,"budget":0})).unwrap();
    assert_eq!(r["status"], "unknown");
    assert_eq!(r.get("impossible"), Some(&Value::Null));
    assert!(r["certificate"].is_null());
    let mut invalid = m;
    invalid.goal = nietslov::manifest::Goal::Impossible(false);
    assert!(invalid.compile().is_err());
    for bad in [
        problem(json!({"x":"integer"}), &[]),
        problem(json!({"x":"real"}), &["x=0"]),
        problem(json!({"x":"integer"}), &["not (x<1)"]),
        problem(json!({"x":"integer"}), &["not (x=0 and y=1)"]),
        problem(json!({"x":"integer"}), &["not (x=0) or x=1"]),
    ] {
        assert!(bad.compile().is_err(), "{bad:?}");
    }
}

#[test]
fn all_frozen_declarations_reach_search_intact() {
    let corpus: Value =
        serde_json::from_str(include_str!("../experiments/impossible100.json")).unwrap();
    let cases = corpus.as_object().unwrap();
    assert_eq!(cases.len(), 100);
    for (name, doc) in cases {
        let m = Manifest::from_value(doc).unwrap();
        let c = m.inspect().unwrap();
        assert_eq!(&json!(m), doc);
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        assert_eq!(d.compiled, c.compiled);
        assert_eq!(d.result.goal, Some(Goal::Impossible), "{name}");
        assert!(!d.result.trials.is_empty(), "{name}");
        if let Some(cert) = d.certificate() {
            assert_eq!(d.impossible(), Some(true), "{name}");
            assert!(cert.verify_against(&m, None).unwrap(), "{name}");
        } else {
            assert_eq!(d.impossible(), None);
        }
    }
}
