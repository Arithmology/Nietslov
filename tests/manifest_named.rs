use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

fn check(s: &str, expected: &str) {
    let m = statement(s);
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let direct = Manifest::Declared(Box::new(d.inferred.clone().expect(s)))
        .discover(DEFAULT_BUDGET)
        .unwrap();
    assert_eq!(
        (direct.compiled, direct.result.work),
        (d.compiled.clone(), d.result.work)
    );
    let c = d.certificate().expect(s);
    assert!(c.verify_against(&m, None).unwrap());
    assert!(!c
        .verify_against(&statement(&format!("{s} Fix the first entry.")), None)
        .unwrap());
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    let ans = &a["answer"];
    assert_eq!(ans.get("value").unwrap_or(&ans["count"]), expected, "{s}");
    assert!(m.discover(0).unwrap().certificate().is_none());
}

#[test]
fn laws_and_conditions_remain_separate() {
    for (how, expected) in [("with", "1/3"), ("without", "0")] {
        check(&format!("Draw two numbers Q,t in order, uniformly {how} replacement from -1 through 1. What is the probability that Q=t?"),expected);
    }
    check("Draw two numbers Q,t in order, uniformly without replacement from -1 through 1. Given Q-t divisible by 2, find the expected value of |t-Q|.","2");
    check("Choose a uniform permutation (p,U,q) of 2 through 4 such that for each fixed spacing h from 1 to 2 the signed differences between entries h places apart are pairwise distinct. Find the expected value of |p-q|.","1");
    // Both (1,2,7) and (2,4,7) qualify. The latter attains the endpoint.
    check("How many three-element subsets of {1,2,4,7} have largest member minus smallest member at least 5 and contain no three distinct members in arithmetic progression?","2");
    check("Two panels independently choose uniform two-person subsets of 4 people with distinct scores 1 through 4. The two panels have the same median score. Find the conditional probability that the panels are disjoint.","1/4");
}

#[test]
fn reversed_and_coincident_slots() {
    for (definition, expected) in [
        ("number of slots from R to Q, including both endpoints", "2"),
        ("number of slots strictly between Q and R", "0"),
        ("absolute difference between the positions of Q and R", "1"),
        ("position of Q minus the position of R", "-1"),
        (
            "number of slots from the earlier of R and Q to Q, including both endpoints",
            "1",
        ),
        ("number of slots strictly between R and R", "0"),
    ] {
        check(&format!("Three tasks Q through S occupy slots 4 through 6 in uniformly random order. Condition on Q preceding R, and R preceding S. Let X be the {definition}. Find the conditional expectation of X."),expected);
    }
}

#[test]
fn ambiguous_laws_and_extra_conditions_stay_open() {
    for s in [
        "Draw two different numbers Q,t in order, uniformly with replacement from 2 through 4. What is the probability that Q=t?",
        "Draw two numbers Q,Q in order, uniformly without replacement from 1 through 4. Find the expected value of Q.",
        "Draw two numbers Q,t in order, uniformly without replacement from 1 through 4. Given q>t, find the expected value of Q.",
        "Choose a uniform permutation (p,q) of 1 through 3. Find the expected value of p.",
        "How many three-element subsets of {1,...,7} contain no three distinct members in geometric progression?",
        "Three tasks Q through S occupy slots 4 through 6 in uniformly random order. Condition on Q immediately preceding R. Find the expected value of Q.",
        "Three tasks Q through S occupy slots 4 through 6 in uniformly random order. Let X be the number of slots from R to Q. Find the expectation of X.",
        "Two panels independently choose uniform two-person subsets of 4 people with tied scores 1 through 4. The two panels have the same median score. Find the conditional probability that the panels are disjoint."
    ]{
        assert_eq!(statement(s).compile().unwrap(),s);
    }
}
