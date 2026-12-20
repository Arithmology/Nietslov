use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn ticket_mass_and_draw_order_are_independent() {
    let s="A hidden gain G equals 1 with probability 1/4 and 2 with probability 3/4. Independently sample u,v in order without replacement from 1 through 4 uniformly. The sensor reports R=Gu+v. Given R at least 5, what is the posterior probability that G=2?";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert!(r.compiled.contains("draw ") && r.compiled.contains("[1, 2, 2, 2]"));
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(
        Manifest::Declared(Box::new(r.inferred.unwrap()))
            .compile()
            .unwrap(),
        r.compiled
    );
    assert!(m.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("G=2", "G=1"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    for x in [
        s.replace("1/4", "1/3"),
        s.replace("1/4", "-1/4").replace("3/4", "5/4"),
        s.replace("without", "with"),
        s.replace("R=", "u="),
        s.replace("Given R", "Given T"),
        s.replace("u,v", "u,u"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
#[test]
fn deletion_applies_to_every_overlapping_quota() {
    let s="Four voters have weights 1,1,1,1. A coalition passes if its weight is at least 1, it contains at least one of the first three voters and at least one of the last three. All coalitions are equally likely. Given that a coalition passes, what is the probability that voters 1 and 4 are both individually critical, meaning removing either one alone makes the coalition fail?";
    // Thirteen passing subsets. Only {1,4} needs both endpoints.
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    assert_eq!(
        json!(r.certificate().unwrap().proof.answer)["value"],
        "1/13"
    );
    for x in [
        s.replace("first three", "first five"),
        s.replace("1 and 4", "1 and 1"),
        s.replace("equally", "not equally"),
        s.replace("either one alone", "both"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}

#[test]
fn sorted_pairs_respect_endpoints_and_diagonal() {
    let s="For every pair of indices 1<=u<v<=4 with gcd(u,v)=1, take the greatest common divisor of the two binomial coefficients C(4,u) and C(4,v). What is the sum of those greatest common divisors?";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    assert_eq!(json!(r.certificate().unwrap().proof.answer)["value"], "10");
    for x in [
        s.replace("u<v", "u<=v"),
        s.replace("C(4,v)", "C(5,v)"),
        s.replace("gcd(u,v)", "gcd(a,b)"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
