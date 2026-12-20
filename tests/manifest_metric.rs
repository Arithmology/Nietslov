use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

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
