use nietslov::{
    api, execute,
    goal::{discover, discover_direct, Answer, CompositionPlan, DEFAULT_BUDGET},
    lean,
};

#[test]
fn matching_extrema_certify_only_the_requested_quantity() {
    for (q, expected) in [
        ("Model real x,y; x+y=10; x>=5; y>=5; find x", "5"),
        ("Model real x,y; x^2+y^2=25; x>=5; find x", "5"),
        ("Model real x,y; x^2+y^2=25; x<=-5; find x", "-5"),
        ("Model real x,y; 3*x+3*y=2; x>=1/3; y>=1/3; find x", "1/3"),
        ("Model real x,y,z; x+y=10; y>=5; x>=5; find 2*x-3", "7"),
    ] {
        assert!(discover_direct(q, DEFAULT_BUDGET).certificate.is_none());
        let d = discover(q, DEFAULT_BUDGET);
        let c = d
            .certificate
            .unwrap_or_else(|| panic!("{q}: {:?}", d.reason));
        assert_eq!(c.problem, q);
        assert!(matches!(&c.answer, Answer::Determined { value, .. } if value==expected));
        assert_eq!(
            c.composition.as_ref().unwrap().plan,
            CompositionPlan::Bounds
        );
        assert!(c.verify());
        assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
        assert!(discover(q, d.work - 1).certificate.is_none());
        assert!(discover(q, 0).certificate.is_none());
    }
}

#[test]
fn no_answer_from_one_bound_or_a_vacuous_identity() {
    for q in [
        "Model real x,y; x+y=10; x>=4; y>=5; find x",
        "Model real x; x>=5; find x",
        "Model real x; x>=5; x<5; find x",
        "Model real x,y; x+y=10; x>=6; y>=6; find x",
        "Model real x,y; x+y=10; x>=5; y>=5; y!=5; find x",
        "Model real x,y; x^2+y^2=25; x>=5; y>0; find x",
        "Model integer x; 2*x>=1; 2*x<=1; find x",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
    for q in [
        "Model real x,y; x+y=10; x>=5; y>=5; find x+y",
        "Model real x,y; x+y=10; x>=5; y>=5; x!=5; find x+y",
    ] {
        let old = discover_direct(q, DEFAULT_BUDGET);
        let new = discover(q, DEFAULT_BUDGET);
        assert_eq!(old.certificate.is_some(), !q.contains("!="));
        assert_eq!(
            serde_json::to_value(old).unwrap(),
            serde_json::to_value(new).unwrap()
        );
    }
}

#[test]
fn replay_binds_both_directions_and_the_assignment() {
    let request = &api::specification("construct").unwrap()["matching_bounds_example"];
    let result = execute(request).unwrap();
    let q = request["problem"].as_str().unwrap();
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert_eq!(result["certificate"], serde_json::json!(c));
    for text in [
        q.replace("x>=5", "x>=4"),
        q.replace("y>=5", "y>=4"),
        q.replace("find", "minimum"),
        q.replace("find x", "find x+1"),
    ] {
        let mut bad = c.clone();
        bad.problem = text;
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
    }
    for change_value in [true, false] {
        let mut bad = c.clone();
        let Answer::Determined { value, example } = &mut bad.answer else {
            panic!()
        };
        if change_value {
            *value = "6".into();
        } else {
            example.insert("y".into(), "4".into());
        }
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_equality_and_existence() {
    for q in [
        "Model real x,y; x+y=10; x>=5; y>=5; find x",
        "Model real x,y; x^2+y^2=25; x>=5; find -2*x+1",
        "Model real x; x>=1; x<=1; find x",
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}
