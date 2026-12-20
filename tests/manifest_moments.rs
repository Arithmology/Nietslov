use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.to_string(),
    }
}

#[test]
fn pairwise_is_weaker_than_joint_independence() {
    let s="Three unbiased bits are pairwise independent. Find the maximum probability that all three are one.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let d = r.inferred.clone().unwrap();
    assert_eq!(json!(d)["unknowns"]["p"]["from"], "0..3");
    assert_eq!(
        Manifest::Declared(Box::new(d))
            .discover(DEFAULT_BUDGET)
            .unwrap()
            .compiled,
        r.compiled
    );
    let c = r.certificate().unwrap();
    // The four equally likely words 111, 100, 010, 001 attain 1/4.
    assert_eq!(json!(c.proof.answer)["value"], "1/4");
    assert!(c.verify_against(&m, None).unwrap());
    assert!(!c
        .verify_against(&statement(&s.replace("pairwise", "mutually")), None)
        .unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
}

#[test]
fn unused_atoms_are_allowed_only_for_bounds() {
    let m=statement("A probability measure on [-2,2] has at most three atoms. Its first three raw moments are 0,1/2,0 in order. Find the greatest possible fourth moment.");
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    assert_eq!(
        json!(d.inferred.unwrap())["unknowns"]["p"]["to"],
        "nonnegative"
    );
    let r = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert_eq!(json!(r.proof.answer)["value"], "2");
    assert!(r.verify_against(&m, None).unwrap());

    let named=statement("A measure consists of two atoms at distinct real positions a,b with unknown positive masses u,v. Its moments of orders 0,1,2,3 are respectively 3,3,9,15. Find its fifth moment.");
    let model = named.compile().unwrap();
    assert!(model.contains("positive u") && model.contains("positive v") && model.contains("a!=b"));
}

#[test]
fn unknown_labels_incomplete_measurements_and_different_laws_stay_open() {
    for s in [
        "Three unbiased bits are mutually independent. Find the maximum probability that all three are one.",
        "Three unbiased bits are pairwise independent. Find the maximum probability that the first two are one.",
        "Three unbiased bits are pairwise independent. Find the maximum probability that all four are one.",
        "Three unbiased bits are pairwise independent. Find the maximum probability that exactly four of the three are zero.",
        "Three independent components J,K,L each have a working probability strictly between 0 and 1. The probabilities of both working in pools JK, KL, JL are respectively 1/2, 1/2. Find the probability that exactly two of the three work.",
        "Three independent components J,K,L each have a working probability strictly between 0 and 1. The probabilities of both working in pools JK, KL, JX are respectively 1/2, 1/2, 1/2. Find the probability that exactly two of the three work.",
        "A probability measure on [-2,2] has at most three atoms. Its first three raw moments are 0,1/2 in order. Find its greatest possible fourth moment.",
        "A measure consists of two atoms at distinct real positions a,b with unknown positive masses u,v. Its moments of orders 0,1,2 are respectively 1,2. Find its third moment.",
        "Let A and B be independent and identically distributed on {0,1}. Given E[C]=1/3, what is the least possible probability that A=B?",
    ]{
        let r=statement(s).discover(DEFAULT_BUDGET).unwrap();
        assert!(r.inferred.is_none()&&r.certificate().is_none(),"{s}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn replay_mixture_consequences_and_both_class_orders() {
    for values in [
        "5/9, 5/9, 5/9, 1/3, 1/3, 1/3, 17/81",
        "3/5, 3/5, 3/5, 17/45, 17/45, 17/45, 11/45",
    ] {
        let text = format!("Three binary readings J,K,L are conditionally independent given a binary latent class. Class and conditional outcome probabilities are strictly positive. The expectations of J,K,L,JK,JL,KL,JKL respectively are {values}. What is the probability that two independent subjects belong to different latent classes?");
        let c = statement(&text)
            .discover(DEFAULT_BUDGET)
            .unwrap()
            .certificate()
            .unwrap();
        assert!(nietslov::lean::verify_goal(&c.proof).unwrap());
    }
}
