use nietslov::manifest::Manifest;
use serde_json::json;
#[test]
fn permanent_retains_every_bijection_and_checks_both_axes() {
    let p = Manifest::from_value(&json!({"version":1,"unknowns":{"T":{"type":"matrix","rows":3,"columns":3,"domain":"nonnegative","symmetric":false}},"constraints":[{"forall":{"i":"1..3"},"require":"sum(j in 1..3:T(i,j))=3"},{"forall":{"i":"1..3"},"require":"sum(j in 1..3:T(j,i))=3"}],"goal":{"minimum":"permanent(T)"}})).unwrap().compile().unwrap();
    assert_eq!(p.matches("=3").count(), 6);
    assert_eq!(p.matches('*').count(), 12);
    for (n, m) in [(7, 7), (2, 3)] {
        let v = json!({"version":1,"unknowns":{"B":{"type":"matrix","domain":"real","rows":n,"columns":m}},"goal":{"find":"permanent(B)"}});
        assert!(Manifest::parse(&v.to_string()).unwrap().compile().is_err());
    }
}
