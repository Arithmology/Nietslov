use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn games_need_a_shared_distribution() {
    let s="In a zero-sum game the row player maximizes and the column player minimizes. The row payoff matrix is [[0,2,2],[2,0,2]]. Both may randomize. Find the value of the game.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "1");
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(
        Manifest::Declared(Box::new(r.inferred.unwrap()))
            .compile()
            .unwrap(),
        r.compiled
    );
    assert!(m.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("0,2,2", "0,3,2"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    for x in [
        s.replace("0,2,2", "0,2"),
        s.replace("may randomize", "use pure strategies"),
        s.replace("column player minimizes", "column player maximizes"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}

#[test]
fn fixation_counts_and_sampling_law_must_match() {
    let s="In a population of three, the next generation consists of three independent uniform choices of parents with replacement. Offspring inherit the parent’s type. With one of type A and two of type B initially, what is the expected number of generations to fixation?";
    let r = statement(s).discover(DEFAULT_BUDGET).unwrap();
    assert_eq!(json!(r.certificate().unwrap().proof.answer)["value"], "3");
    for x in [
        s.replace("three independent", "two independent"),
        s.replace("two of", "three of"),
        s.replace("with replacement", "without replacement"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}

#[test]
fn binary_percentages_use_the_observed_outcome() {
    let s="Let a,b,c,d,e,f,g,h be the nonnegative percentages in the eight cells of (treatment, outcome if untreated, outcome if treated), in binary order 000 to 111. Observed (treatment,actual outcome) percentages are 25,25,25,25 in binary order. The percentages with positive potential outcomes under no treatment and treatment are respectively 52 and 48. Assume c>=d and f>=h. What is the largest possible percentage with different potential outcomes?";
    let p = statement(s).compile().unwrap();
    assert!(p.contains("a+b=25") && p.contains("f+h=25") && p.contains("maximum b+c+f+g"));
    for x in [
        s.replace("25,25", "25,26"),
        s.replace("binary order 000", "binary order 001"),
        s.replace("c>=d", "z>=d"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
