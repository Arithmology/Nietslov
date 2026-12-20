use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn the_series_must_start_at_a_simple_root() {
    let s="Consider the eigenvalue branch P(t) through 2 of the symmetric matrix [[2,2t],[2t,3]]. Write P(t)=sum c_i t^i near 0. Compute c_4+c_2+c_0.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "14");
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(
        Manifest::Declared(Box::new(r.inferred.unwrap()))
            .compile()
            .unwrap(),
        r.compiled
    );
    assert!(m.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("2t", "3t"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    for x in [
        s.replace("2t,3", "2t,2"),
        s.replace("through 2", "through 1"),
        s.replace("2t,3", "4t,3"),
        s.replace("t^i", "t^j"),
        s.replace("c_4", "d_4"),
        s.replace("c_4", "c_10000"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}

#[test]
fn proper_divisors_exclude_earlier_returns() {
    let s="For the function g(w)=w^2-3, take a real orbit of exact period four. Write a,b,c,d for its four consecutive points. Find a+b.";
    let p = statement(s).compile().unwrap();
    assert!(p.contains("a!=b") && p.contains("a!=c") && p.contains("a=d^2-3"));
    for x in [
        s.replace("period four", "period three"),
        s.replace("a,b,c,d", "a,b,a,d"),
        s.replace("exact period", "period dividing"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}

#[test]
fn tangent_contacts_and_crossing_parameters_are_bound() {
    let s="The plane curve p(w)=(w^2, w^3-4w) meets itself at two distinct real parameters a,b. Find the square of the determinant of its two velocity vectors p'(a), p'(b).";
    let p = statement(s);
    let c = p.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "4096");
    assert!(c.verify_against(&p, None).unwrap());
    for x in [
        s.replace("p'(b)", "p'(a)"),
        s.replace("distinct real", "real"),
        s.replace("4w", "4y"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
    let h="A conic H(s,t)=a*s^2+b*s*t+c*t^2+d*s+e*t-25=0 passes through [(5,0), (3,4), (-5,0), (0,-5), (0,5)]. Its tangents at the first and last points meet at (u,v). Determine u+2v.";
    let m = statement(h);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    assert!(r.compiled.contains("!=0"));
    assert_eq!(json!(r.certificate().unwrap().proof.answer)["value"], "15");
    for x in [
        h.replace("s^2", "s^3"),
        h.replace("first and last", "first and third"),
        h.replace("(u,v)", "(d,v)"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
