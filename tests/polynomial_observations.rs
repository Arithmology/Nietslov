use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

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
    let s="Three real polynomials U,V,W of degree at most five satisfy U(z)²+V(z)²+W(z)²=(1+z²)⁵ identically. Maximize U′(0)²+V′(0)²+W′(0)².";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "25");
    let direct = Manifest::Declared(Box::new(r.inferred.unwrap()));
    assert_eq!(direct.compile().unwrap(), r.compiled);
    assert!(c.verify_against(&m, None).unwrap());
    let changed = r.compiled.replacen("(2)*", "(3)*", 1);
    assert_ne!(changed, r.compiled);
    c.proof.problem = changed;
    assert!(!c.proof.verify());
}

#[test]
fn inconsistent_roles_or_incomplete_limits_are_not_rewritten() {
    for s in [
        "Calculate the integral from 0 to 3 of (2u-1)^2 dz.",
        "On [-1,1] a real polynomial g of degree at most 5 has integral of g^2 equal to one. The integrals of u^jg vanish for r from 0 to 2. Minimize the integral of (1-u^2)(g')^2 on the same interval.",
        "Approximate v^4 on [0,1] by a real polynomial q of degree at most two with q(0)=0, q(1)=1 and integral 1/5. Find the minimum integral of (q-v^3)^2.",
        "Two real polynomials A,B,C of degree at most five satisfy A(y)^2+B(y)^2+C(y)^2=(1+y^2)^5 identically. Maximize A'(0)^2+B'(0)^2+C'(0)^2.",
        "A C² cubic spline on [1,5] consists of polynomials of degree at most 3 on [1,4] and [3,5]. It interpolates (1,1), (4,16), (5,25) and has slopes 2 and 10 at the two endpoints. Compute the integral of its squared second derivative from 1 to 5."
    ]{
        assert_eq!(statement(s).compile().unwrap(),s);
    }
}
