use nietslov::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn labeled_choices_replay_with_explicit_declarations() {
    for (s,expected) in [
        ("Label the vertices of a complete graph -4 through -1. An edge is orange when its endpoints differ by a prime number. Count its spanning trees with exactly 2 orange edges and degree 1 at vertex -4.","4"),
        ("For permutations A,B of 3 letters write [R,S]=RSR⁻¹S⁻¹. How many ordered pairs satisfy [A,B]=identity?", "18"),
        ("On vertices -2 through 2 join i<j when j-i is in {1,3} or i+j=-1. Independently keep each edge with probability one half. Find the probability that 2 and -2 remain connected.","15/32"),
        ("A bag contains t tokens marked t for t=1,…,3. Draw 5 times uniformly with replacement. Given all three labels appeared, what is the probability that at least 3 unordered pairs of draw positions have equal labels?","28/61"),
        ("What is the largest subset of the 9 two-tuples over the field of three elements containing no three distinct tuples with coordinatewise sum zero?","4"),
        ("Use one copy of each of the 2 free trominoes to cover a fixed 3 by 2 rectangle. Rotations and flips of pieces are allowed. How many tilings are there when the board is labeled?","0"),
    ]{
        let m=statement(s);
        let d=m.discover(DEFAULT_BUDGET).unwrap();
        let c=d.certificate().expect(s);
        assert!(c.verify_against(&m,None).unwrap());
        assert!(!c.verify_against(&statement("Count a different family"),None).unwrap());
        let a=match &c.proof.answer{Answer::Count{count}=>count,Answer::Value{value}=>value,_=>panic!()};
        assert_eq!(a,expected);
        let explicit=Manifest::from_value(&json!(d.inferred.unwrap())).unwrap().discover(DEFAULT_BUDGET).unwrap();
        assert_eq!(d.compiled,explicit.compiled);
        assert_eq!(d.result.work,explicit.result.work);
        assert!(m.discover(0).unwrap().certificate().is_none());
    }
}

#[test]
fn composition_needs_bijections_on_the_same_set() {
    let f = json!({"type":"function","from":"-2..0","to":"-2..0","sampling":"draw"});
    let input = json!({"version":1,"unknowns":{"alpha":f,"beta":f},"constraints":["compose(alpha,beta,alpha^-1,beta^-1)=identity"],"goal":{"count":"all"}});
    let c = Manifest::from_value(&input)
        .unwrap()
        .discover(DEFAULT_BUDGET)
        .unwrap();
    assert!(matches!(&c.certificate().unwrap().proof.answer,Answer::Count{count}if count=="18"));
    for (k, v) in [("from", "1..3"), ("to", "1..3"), ("sampling", "pick")] {
        let mut bad = input.clone();
        bad["unknowns"]["alpha"][k] = json!(v);
        assert!(Manifest::from_value(&bad).unwrap().compile().is_err());
    }
}
#[test]
fn reject_ambiguous_and_incomplete_statements() {
    for s in [
        "For permutations X,Y of 3 letters write [U,V]=U. How many ordered pairs satisfy [Y,Q]=identity?",
        "For permutations X,Y of 3 letters. How many ordered triples satisfy XY=identity?",
        "For permutations X,Y of 3 letters. How many ordered pairs satisfy XY=Y?",
        "For permutations X,Y of 3 letters. How many ordered pairs satisfy XZ=identity?",
        "A bag contains i tokens marked I for i=1,…,2. Draw 6 times uniformly with replacement. Given both labels appeared, what is the probability that at least 3 unordered pairs of draw positions have equal labels?",
        "A bag contains i tokens marked i for i=1,…,3. Draw 6 times uniformly with replacement. Given both labels appeared, what is the probability that at least 3 unordered pairs of draw positions have equal labels?",
        "On vertices 1 through 5 join i<j when j-i is in {1,3} or i+j=5. Independently keep each edge with probability one third. Find the probability that 1 and 5 remain connected.",
        "A bag contains k tokens marked k for k=1,…,4. Draw 5 times uniformly without replacement. Given all four labels appeared, what is the probability that exactly 1 unordered pairs of draw positions have equal labels?",
        "What is the largest subset of the 16 two-tuples over the field of four elements containing no three distinct tuples with coordinatewise sum zero?",
        "Use one copy of each of the 4 free tetrominoes to cover a fixed 4 by 4 rectangle. Rotations and flips of pieces are allowed. How many tilings are there when the board is labeled?",
    ]{assert_eq!(statement(s).compile().unwrap(),s);}
}

#[test]
fn frequency_uses_positions_and_keeps_signed_marks() {
    // Every position has three equally likely physical outcomes.
    let m = Manifest::from_value(&json!({
        "version":1,
        "unknowns":{"aux1":{"type":"function","from":"1..17","to":[-2,-2,3]}},
        "goal":{"expectation":"frequency(aux1,-2)"}
    }))
    .unwrap();
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let c = d.certificate().unwrap();
    assert!(matches!(&c.proof.answer,Answer::Value{value} if value=="34/3"));
    assert!(c.verify_against(&m, None).unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
}

#[test]
fn shared_frequencies_are_scoped_by_family_and_label() {
    let f = json!({"type":"function", "from":"1..7","to":"0..1"});
    let m = Manifest::from_value(&json!({
        "version":1,"unknowns":{"x":f, "y":f},
        "constraints":["frequency(x,0)=2","frequency(y,0)=4"],
        "goal":{"expectation":"frequency(x,1)+frequency(y,0)"}
    }))
    .unwrap();
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    assert_eq!(d.compiled.matches("let ").count(), 6);
    let c = d.certificate().unwrap();
    assert!(matches!(&c.proof.answer,Answer::Value{value} if value=="9"));
    assert!(c.verify_against(&m, None).unwrap());
}
