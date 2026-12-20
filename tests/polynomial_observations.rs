use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

#[test]
fn the_same_coefficients_govern_all_observations() {
    // g(t)=1+3t. A change to either observation must invalidate replay.
    let m = |value| {
        Manifest::from_value(&json!({"version":1,"unknowns":{"g":{"type":"polynomial","field":"real","max_degree":1}},"constraints":["coefficient(g(t),t,1)=3",format!("integral(g(t),t,0,2)={value}")],"goal":{"find":"g(3)"}})).unwrap()
    };
    let r = m(8).discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "10");
    assert!(c.verify_against(&m(8), None).unwrap());
    assert!(!c.verify_against(&m(9), None).unwrap());
    c.manifest = m(9);
    assert!(!c.verify_against(&m(9), None).unwrap());
    assert!(m(8).discover(0).unwrap().certificate().is_none());
}

#[test]
fn projections_respect_scope_and_exact_endpoints() {
    let evaluate =
        |s: &str| Manifest::from_value(&json!({"version":1,"goal":{"evaluate":s}})).unwrap();
    for (s, x) in [
        ("integral(3*t^2,t,-1/2,1/2)", "1/4"),
        ("coefficient((2*x+1)^4,x,2)", "24"),
        ("coefficient(integral((t+u)^2,t,0,2),u,1)", "4"),
        ("coefficient(1-t^4,t,2)", "0"),
    ] {
        let m = evaluate(s);
        let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
        assert_eq!(json!(c.proof.answer)["value"], x);
        assert!(c.verify_against(&m, None).unwrap());
    }
    for s in [
        "coefficient(1/t,t,2)",
        "coefficient(a^2,t,1)",
        "coefficient(t,t,-1)",
        "coefficient(t,t,1,2)",
        "integral(x,x,1/0,1)",
        "coefficient(integral(t,t,0,1),t,0)",
    ] {
        assert!(evaluate(s).compile().is_err(), "{s}");
    }
    let shadow = Manifest::from_value(
        &json!({"version":1,"unknowns":{"t":"real"},"goal":{"find":"coefficient(t,t,1)"}}),
    )
    .unwrap();
    assert!(shadow.compile().is_err());
}

#[test]
fn collected_products_preserve_multiplicity() {
    let m=Manifest::from_value(&json!({"version":1,"unknowns":{"U":{"type":"polynomial","field":"real","max_degree":5},"V":{"type":"polynomial","field":"real","max_degree":5},"W":{"type":"polynomial","field":"real","max_degree":5}},"constraints":[{"forall":{"order":"0..10"},"require":"coefficient(U(z)^2,z,order)+coefficient(V(z)^2,z,order)+coefficient(W(z)^2,z,order)=coefficient((1+z^2)^5,z,order)"}],"goal":{"maximum":"U'(0)^2+V'(0)^2+W'(0)^2"}})).unwrap();
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "25");
    let direct = m.clone();
    assert_eq!(direct.compile().unwrap(), r.compiled);
    assert!(c.verify_against(&m, None).unwrap());
    let changed = r.compiled.replacen("(2)*", "(3)*", 1);
    assert_ne!(changed, r.compiled);
    c.proof.problem = changed;
    assert!(!c.proof.verify());
}
