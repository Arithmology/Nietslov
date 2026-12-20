use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn positive_denominators_are_required_before_lifting() {
    let s="For 5 positive reals w_0,...,w_4, determine the minimum of sum_{i=0}^{4} w_i/(w_(i+1)+w_(i+2)), with indices modulo 5.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "5/2");
    assert!(r.compiled.contains("positive aux"));
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(
        Manifest::Declared(Box::new(r.inferred.unwrap()))
            .compile()
            .unwrap(),
        r.compiled
    );
    assert!(m.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("positive", "nonnegative"));
    assert!(!c.manifest.compile().unwrap().contains("positive aux"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    for x in [
        s.replace("modulo 5", "modulo 6"),
        s.replace("w_4", "v_4"),
        s.replace("^{4}", "^{5}"),
        s.replace(", with indices modulo 5", ""),
        s.replace("(i+2)", "(j+2)"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
#[test]
fn permanent_retains_every_bijection_and_checks_both_axes() {
    let s="Among nonnegative real 3 by 3 matrices T in which every row and column sums to 3, find the smallest possible sum over permutations p of {1,...,3} of the product over i=1,...,3 of T_(i,p(i)).";
    let p = statement(s).compile().unwrap();
    assert_eq!(p.matches("=3").count(), 6);
    assert_eq!(p.matches('*').count(), 12);
    for x in [
        s.replace("3 by 3", "3 by 2"),
        s.replace("p(i)", "p(j)"),
        s.replace("1,...,3", "1,...,4"),
        s.replace(" and column", ""),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
    for (n, m) in [(7, 7), (2, 3)] {
        let v = json!({"version":1,"unknowns":{"B":{"type":"matrix","domain":"real","rows":n,"columns":m}},"goal":{"find":"permanent(B)"}});
        assert!(Manifest::parse(&v.to_string()).unwrap().compile().is_err());
    }
}

#[test]
fn active_pairs_and_distinct_index_pairs() {
    let s="From 7 labeled sites on the unit sphere in two-dimensional Euclidean space, where the sites may be chosen freely and inactive sites may coincide, how many can be active if every two active sites have distance at least one?";
    let p = statement(s).compile().unwrap();
    assert_eq!(p.matches(">=").count(), 21);
    for x in [
        s.replace("may coincide", "are distinct"),
        s.replace("active sites have", "sites have"),
        s.replace("at least", "at most"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
    let s="6 real numbers z_0,...,z_5 satisfy sum_{i<j}(z_i-z_j)^2=9. Find the minimum of sum_{i<j}(z_i-z_j)^4.";
    let p = statement(s).compile().unwrap();
    assert_eq!(p.matches("^4").count(), 15);
    assert_eq!(p.matches("^2").count(), 15);
    assert!(p.contains("let aux"));
    let x = s.replace("i<j", "i<=j");
    assert_eq!(statement(&x).compile().unwrap(), x);
}
