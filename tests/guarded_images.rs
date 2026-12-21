use nietslov::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    manifest::Manifest,
};
use serde_json::json;

fn manifest(test: &str, target: &str) -> Manifest {
    Manifest::from_value(&json!({
        "version":1,"unknowns":{"t":"rational"},
        "constraints":["(3*t-2)^2*(3*t+2)*(t-5)=0", test],
        "goal":{"image":target}
    }))
    .unwrap()
}

#[test]
fn exact_comparisons_and_boundaries() {
    for (test, expected) in [
        ("3*t<2", vec!["-2/3"]),
        ("2>=3*t", vec!["-2/3", "2/3"]),
        ("3*t>2", vec!["5"]),
        ("3*t!=2", vec!["-2/3", "5"]),
        ("t*(t-5)<=0", vec!["2/3", "5"]),
        ("(3*t-2)/(-7)>=0", vec!["-2/3", "2/3"]),
        ("t*t<4/9", vec![]),
    ] {
        let m = manifest(test, "t");
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        let c = d
            .certificate()
            .unwrap_or_else(|| panic!("{test} {:?}", d.result.reason));
        assert_eq!(json!(c.proof.answer)["values"], json!(expected), "{test}");
        assert!(c.verify_against(&m, None).unwrap());
        assert!(m
            .discover(d.result.work - 1)
            .unwrap()
            .certificate()
            .is_none());
        assert!(m.discover(d.result.work).unwrap().certificate().is_some());
        assert!(c.proof.lean_source().is_err());
    }
}

#[test]
fn filter_before_mapping_and_check_even_discarded_roots() {
    let m = manifest("t>0", "2+t^2");
    let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert!(c.verify_against(&m, None).unwrap());
    assert!(!c.verify_against(&manifest("t<0", "2+t^2"), None).unwrap());
    assert_eq!(json!(c.proof.answer)["values"], json!(["22/9", "27"]));
    assert_eq!(json!(c.proof.answer)["examples"][0]["t"], "2/3");
    let mut bad = c.proof.clone();
    let proof = bad.projection.as_mut().unwrap();
    proof.preimages.as_mut().unwrap().remove(0);
    proof.powers.remove(0);
    assert!(!bad.verify());
    let mut bad = c.proof.clone();
    bad.projection.as_mut().unwrap().preimages = None;
    assert!(!bad.verify());
    let mut bad = c.proof.clone();
    bad.problem = manifest("t<0", "2+t^2").compile().unwrap();
    assert!(!bad.verify());
    let mut bad = c.proof;
    let Answer::Image { examples, .. } = &mut bad.answer else {
        panic!()
    };
    examples[0].insert("t".into(), "-2/3".into());
    assert!(!bad.verify());
    let d = discover(
        "Image t^2 given (t+3)*t*(t-3)=0; t>=-3; t<=3; t!=0",
        DEFAULT_BUDGET,
    );
    let mut proof = d.certificate.unwrap();
    assert_eq!(json!(proof.answer)["values"], json!(["9"]));
    assert!(proof.verify());
    proof.problem = "Image t^2 given (t+3)*t*(t-3)=0".into();
    assert!(!proof.verify());
}

#[test]
fn unresolved_or_invalid_is_never_an_empty_image() {
    for q in [
        "Image t given t^2=2; t<0",
        "Image t given t^2=2; t>99",
        "Image t given t^2=1; u^2=1; u>0",
        "Image t given t^2=1; 0<t<2",
        "Image t given t^2=1; t/0>0",
        "Image t given t>0",
        "Image t given t=1; t>0; t>0; t>0; t>0; t>0; t>0; t>0; t>0",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert!(d.certificate.is_none(), "{q}");
        assert!(d.reason.is_some());
    }
}

#[test]
fn positive_even_cofactor_requires_an_ordered_axis() {
    let q = "Image t given (t+4)*(t^4+7*t^2+2)=0; t<0";
    let mut c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert_eq!(json!(c.answer)["values"], json!(["-4"]));
    // Preserve the polynomial identity but introduce a sign-indefinite term.
    c.problem = q.replace("7*t^2", "7*t");
    c.projection.as_mut().unwrap().positive_factor.swap(1, 2);
    assert!(!c.verify());
    assert!(discover("Image t given t^3+2=0; t<0", DEFAULT_BUDGET)
        .certificate
        .is_none());
    assert!(discover("Image t given t^2+2=0", DEFAULT_BUDGET)
        .certificate
        .is_none());
}

#[test]
fn wider_coordinates_keep_the_degree_bound() {
    let q = "Image t+1 given t=(7^30)^4; t^2>4";
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    let expensive = q.replace("t^2", "t^30");
    let d = discover(&expensive, DEFAULT_BUDGET);
    assert!(d.certificate.is_none());
    assert_eq!(d.reason.as_deref(), Some("projection limit"));
    let mut bad = c;
    bad.problem = expensive;
    assert!(!bad.verify());
}
