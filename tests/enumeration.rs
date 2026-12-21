use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};
fn decl(m: Value) -> Manifest {
    Manifest::from_value(&json!({"version":1,"goal":{"measure":m}})).unwrap()
}
fn test(q: Value, answer: &str) {
    let d = decl(q);
    let r = d.discover(1_000_000).unwrap();
    let mut c = r.certificate().unwrap();
    let v = match &c.proof.answer {
        Answer::Value { value } => value,
        Answer::Count { count } => count,
        _ => panic!(),
    };
    assert_eq!(v, answer);
    assert!(c
        .verify_against(&d, Some(Resources::with_work(r.result.work)))
        .unwrap());
    let short = Resources::with_work(r.result.work - 1);
    assert!(c.verify_against(&d, Some(short)).is_err());
    assert!(d
        .discover_with_resources(short)
        .unwrap()
        .certificate()
        .is_none());
    c.proof.answer = Answer::Count { count: "-1".into() };
    assert!(!c.verify_against(&d, None).unwrap());
}

#[test]
fn homogeneous_incidence_and_marked_domains() {
    test(
        json!({"domain":{"curves":{"projective_space":3,"genus":0,"degree":1}},"constraints":["irreducible",{"general_linear_spaces":{"codimension":2,"count":4}}]}),
        "2",
    );
    test(
        json!({"domain":{"curves":{"projective_space":4,"genus":0,"degree":4}},"constraints":["irreducible",{"general_points":7}]}),
        "1",
    );
    test(
        json!({"dimension":{"cohomology":{"space":{"stable_curves":{"genus":0,"marked":6}},"field":"Q"}}}),
        "34",
    );
}
#[test]
fn include_hyperplane_sections_and_multiple_covers() {
    for equations in [vec![3, 3], vec![3, 1, 3]] {
        test(
            json!({"coefficients":{"given":{"gromov_witten":{"projective_space":equations.len()+3,"hypersurfaces":equations,"genus":0,"marks":0}},"divisor_convolution":{"power":-3},"index":1}}),
            "1053",
        );
    }
}
#[test]
fn symmetric_and_unrestricted_boxes() {
    test(json!({"domain":{"ideals":{"product":[2,2,2]}}}), "20");
    test(
        json!({"domain":{"ideals":{"product":[2,2,2]}},"constraints":["symmetric"]}),
        "5",
    );
    test(json!({"domain":{"ideals":{"product":[3,4]}}}), "35");
    test(
        json!({"domain":{"cellular_maps":{"edges":2,"genus":1,"orientable":true}},"constraints":["connected"],"quotient":["orientation_preserving"]}),
        "1",
    );
}
#[test]
fn unknowns_and_wrong_dimension_are_not_answers() {
    for q in [
        json!({"domain":{"curves":{"projective_space":4,"degree":2,"genus":0}},"constraints":["irreducible",{"general_points":3}]}),
        json!({"domain":{"cellular_maps":{"edges":3,"genus":0,"orientable":false}},"constraints":["connected"],"quotient":["orientation_preserving"]}),
        json!({"domain":{"ideals":{"product":[1,2,1]}},"constraints":["symmetric"]}),
        json!({"coefficients":{"given":{"gromov_witten":{"projective_space":5,"hypersurfaces":[4,4],"genus":0,"marks":0}},"divisor_convolution":{"power":-3},"index":1}}),
    ] {
        assert!(decl(q).compile().is_err());
    }
}
