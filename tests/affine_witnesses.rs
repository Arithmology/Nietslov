use nietslov::{
    api, execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};

fn prove(problem: &str, want: &str) -> Certificate {
    let d = discover(problem, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{problem}: {:?}", d.reason));
    assert!(matches!(&c.answer,Answer::Determined{value,..} if value==want));
    assert_eq!(c.problem, problem);
    assert!(c.projection.is_none());
    assert!(c.verify());
    assert_eq!(
        discover(problem, d.work).certificate.unwrap().answer,
        c.answer
    );
    assert!(discover(problem, 0).certificate.is_none());
    c
}

#[test]
fn legal_examples_need_not_include_the_origin_or_a_unit_vector() {
    for (q, v) in [
        (
            "Model real a,b,c; mean(a,b,c)=18; a>9; b>a; c>b; find a+b+c",
            "54",
        ),
        (
            "Model real a,b,c; mean(a,b,c)=18; a>9; b>a; c>b; find (a+b+c)^2",
            "2916",
        ),
        ("Model real x,y; x+y=25; x>=12; y>=13; find x+y", "25"),
        ("Model real x,y; x+y=25; x< -100; find x+y", "25"),
        ("Model real x,y; x+y=25; x>100; find x+y", "25"),
        ("Model real x,y; x+y=25; x>11/2; x<23/4; find x+y", "25"),
        ("Model natural x,y; x+y=25; x>6; y>6; find x+y", "25"),
        (
            "Model real x,y,z,t; x+y=17; z+t=33; x>3; y>6; t>=5; z>=20; find x+y-z-t",
            "-16",
        ),
    ] {
        prove(q, v);
    }
}

#[test]
fn a_forced_expression_cannot_replace_existence() {
    for q in [
        "Model real x,y; x+y=25; x>12; y>=13; find x+y",
        "Model real x,y; x+y=25; x>=12; y>=13; x!=12; find x+y",
        "Model real a,b,c; a+b+c=24; a>b; b>c; c>=8; find a+b+c",
        "Model real x,y; x+y=25; x>5; y>5; find x-y",
        "Model natural x,y; x+y=25; x>3; x<4; find x+y",
        "Model real x,y; x+y=25; x^2<0; find x+y",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn the_public_request_and_every_guard_survive_replay() {
    let spec = api::specification("construct").unwrap();
    let q = &spec["affine_example"];
    let result = execute(q).unwrap();
    let mut c = prove(q["problem"].as_str().unwrap(), "3");
    assert_eq!(result["certificate"], serde_json::json!(c));
    let Answer::Determined { example, .. } = &mut c.answer else {
        unreachable!()
    };
    // These values satisfy the equations and give the right answer,
    // but equality at either strict boundary is forbidden.
    for (k, v) in [("x", "3"), ("y", "2"), ("z", "6")] {
        example.insert(k.into(), v.into());
    }
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rechecks_the_recovered_point_and_the_whole_conclusion() {
    let c = prove("Model real x,y,z; x+y=5; y+z=8; x>2; z<6; find z-x", "3");
    assert!(lean::verify_goal(&c).unwrap());
}
