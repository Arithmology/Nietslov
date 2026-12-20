use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn label_convention_is_part_of_the_question() {
    let s="Count the congruence classes of nondegenerate Euclidean tetrahedra with positive integer edge lengths and longest edge exactly 4. Vertices are unlabeled and mirror images are identified. There are no area or volume integrality conditions.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(r.compiled.matches("<=").count(), 23);
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(
        Manifest::Declared(Box::new(r.inferred.unwrap()))
            .compile()
            .unwrap(),
        r.compiled
    );
    assert!(m.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("unlabeled", "labeled"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    let other = c
        .manifest
        .discover(DEFAULT_BUDGET)
        .unwrap()
        .certificate()
        .unwrap();
    assert_ne!(json!(c.proof.answer), json!(other.proof.answer));
    for x in [
        s.replace("identified", "distinct"),
        s.replace("unlabeled", "marked"),
        s.replace("exactly", "at most"),
        s.replace("nondegenerate ", ""),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
#[test]
fn integral_measures_require_all_faces_and_strict_positivity() {
    let s="Among Euclidean tetrahedra with positive integer edge lengths, face areas and volume, find the minimum diameter.";
    let m = statement(s);
    let p = m.compile().unwrap();
    assert_eq!(p.matches("=16*").count(), 4);
    assert_eq!(p.matches(">0").count(), 11);
    assert!(p.contains("=288*v^2"));
    assert!(m.discover(1).unwrap().certificate().is_none());
    for x in [
        s.replace("face areas and ", ""),
        s.replace("positive", "nonnegative"),
        s.replace("minimum", "maximum"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
