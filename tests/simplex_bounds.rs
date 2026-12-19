use nietslov::{
    api,
    goal::{discover, Answer, BoundIdentity, DEFAULT_BUDGET},
    lean,
};

#[test]
fn the_global_identity_and_witness_are_both_required() {
    let spec = api::specification("construct").unwrap();
    let q = spec["simplex_bounds_example"]["problem"].as_str().unwrap();
    let d = discover(q, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    let Answer::Extremum {
        value,
        example,
        identity: Some(BoundIdentity::SimplexSquares),
        ..
    } = &c.answer
    else {
        panic!()
    };
    assert_eq!(value, "73/16");
    assert_eq!(
        (&example["x"][..], &example["y"][..], &example["z"][..]),
        ("5/8", "3/8", "0")
    );
    assert!(c.verify());
    assert!(discover(q, d.work - 1).certificate.is_none());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    for problem in [
        q.replace("maximum", "minimum"),
        q.replace("4*x*y", "4*x*y+12*y*z"),
        q.replace("nonnegative", "real"),
        q.replace("nonnegative", "natural"),
        q.replace("maximum", "x<1/2; maximum"),
    ] {
        let mut bad = c.clone();
        bad.problem = problem;
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
    }
    let mut bad = c.clone();
    let Answer::Extremum { example, .. } = &mut bad.answer else {
        panic!()
    };
    example.insert("x".into(), "1/2".into());
    assert!(!bad.verify());
    let mut bad = c;
    let Answer::Extremum { value, .. } = &mut bad.answer else {
        panic!()
    };
    *value = "5".into();
    assert!(!bad.verify());
}

#[test]
fn a_negative_cubic_remainder_blocks_a_false_edge_bound() {
    // All edges peak at 1/4. The barycenter achieves 1/3.
    let p = "Model nonnegative a,b,c; a+b+c=1; maximum a*b+b*c+c*a";
    assert!(discover(p, DEFAULT_BUDGET).certificate.is_none());
}

#[test]
#[ignore = "requires pinned Lean"]
fn oriented_weighted_slices_verify() {
    for q in [
        "Model nonnegative a,b,c; 6=2*a+3*b+5*c; minimum 7-6*a*b-5*a*c",
        "Model nonnegative x,y,z; x+y+z=1; maximum 4*x*y+x+3",
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}
