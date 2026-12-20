use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.to_string(),
    }
}

#[test]
fn signed_area_preserves_sign_and_dimension() {
    let request =
        |s: &str| Manifest::from_value(&json!({"version":1,"goal":{"evaluate":s}})).unwrap();
    for (s, y) in [
        ("orient((0,0),(0,3),(4,0))", "-12"),
        ("orient((1,1),(3,1),(1,3/2))", "1"),
        ("orient((1,1),(2,2),(4,4))", "0"),
    ] {
        let m = request(s);
        let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
        assert_eq!(json!(c.proof.answer)["value"], y);
        assert!(c.verify_against(&m, None).unwrap());
    }
    assert!(request("orient((1,2),(3,4),(1,2,3))").compile().is_err());
}

#[test]
fn containment_includes_each_radius() {
    let s="Closed balls in three dimensions have data (x,y,z,radius) (-2,0,0,3), (4,0,0,1). Find the smallest radius of a ball containing both.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let direct = Manifest::Declared(Box::new(r.inferred.clone().unwrap()))
        .discover(DEFAULT_BUDGET)
        .unwrap();
    assert_eq!(direct.compiled, r.compiled);
    assert!(r.compiled.contains("r>=3") && r.compiled.contains("r>=1"));
    let c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "5");
    assert!(c.verify_against(&m, None).unwrap());
    assert!(!c
        .verify_against(&statement(&s.replace(",3)", ",1)")), None)
        .unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
}

#[test]
fn undefined_points_missing_signs_and_mismatched_counts_stay_open() {
    for s in [
        "Let A=(0,0), B=(1,1), C=(2,0), D=(3,1). Let X be the intersection of lines AB and CD. Find the squared distance between X and A.",
        "Let A=(0,0), B=(1,1), C=(1,0). Let A be the intersection of lines AB and AC. Find the squared area of triangle ABC.",
        "Triangle ABC has vertices A=(0,0), B=(1,1), C=(2,2). Let O be equidistant from A,B,C. Find the squared distance between O and A.",
        "A circle has center (x,r), radius r>0 and passes through (0,0) and (1,0). Find all radii.",
        "A circle has center (x,y), radius r>0 and passes through (0,1) and (1,0). Find all radii.",
        "Closed disks in two dimensions have data (x,y,radius) (1,0,1), (-1,0,2). Find the smallest radius of a disk containing all three.",
        "Closed disks in two dimensions have data (x,y,radius) (1,0,-1), (-1,0,2). Find the smallest radius of a disk containing both.",
        "A right triangle has area 6 and hypotenuse 5 with rational angles. Find its perimeter.",
    ]{
        let r=statement(s).discover(DEFAULT_BUDGET).unwrap();
        assert!(r.inferred.is_none()&&r.certificate().is_none(),"{s}");
    }
}
