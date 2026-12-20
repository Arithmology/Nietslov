use nietslov::{
    goal::{self, Answer, DEFAULT_BUDGET},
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
fn common_total_needs_a_connected_equality_graph() {
    let head = "Space draw a,b,c,d,e,f,g,h,j,k,l,m from [1,2,3,4,5,6,7,8,9,10,11,14];";
    let controls = [
        "let t=a+b+c; where d+e+f=t & g+h+j=t & k+l+m=t",
        "where d+e+f=a+b+c & m+l+k=g+h+j & j+h+g=d+f+e",
    ];
    let mut expected = None;
    for s in controls {
        let d = goal::discover(&format!("{head} {s}; count"), 1_000_000);
        let c = d.certificate.unwrap();
        assert!(c.verify());
        assert!(matches!(&c.answer,Answer::Count{count} if count!="0"));
        assert_eq!(expected.get_or_insert(c.answer.clone()), &c.answer);
    }
    for bad in [
        "where a+b+c=d+e+f & g+h+j=k+l+m",
        "where a+b+c=d+e+f & g+h+j=k+l+m & j+h+h=d+e+f",
        "where a+b+c=d+e+f & g+h+j=k+l+m & j+h+g>=d+e+f",
    ] {
        assert!(goal::discover(&format!("{head} {bad}; count"), 1_000_000)
            .certificate
            .is_none());
    }
}

#[test]
fn preserve_unlabeled_choices_on_labeled_sites() {
    let cases = [
        ("How many green and orange edge colorings of the complete graph on 4 labeled vertices have no monochromatic complete subgraph on 3 vertices? The colors are distinguished.","18"),
        ("Select 4-element subsets from a 5-element set. Every pair of chosen 4-element subsets must intersect and no element may be in every chosen 4-element subset. What is the largest possible family?","5"),
        ("How many domino tilings cover a fixed 5 by 2 grid of unit cells using horizontal or vertical dominoes, without overlap or gaps?","8"),
        ("Select pairs from a six-element set. Every pair of chosen pairs must intersect and no element may be in every chosen pair. What is the largest possible family?","3"),
        ("Three named teams play once per pair with no draws. How many assignments of wins give every team exactly one win?","2"),
        ("Arrange two copies of each number from 1 to 4 in a row. Exactly k terms must lie strictly between the two occurrences of k. How many rows are possible when reversal counts separately?","2"),
        ("On a labeled 4 by 4 chessboard place 4 indistinguishable queens so that none attack. How many placements are there, counting rotations and reflections separately?","2"),
        ("What is the maximum number of ones in a 3 by 2 binary matrix if no two columns have ones in the same two rows?","4"),
    ];
    for (s, value) in cases {
        let m = statement(s);
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        let c = d.certificate().expect(s);
        assert!(c.verify_against(&m, None).unwrap());
        assert!(!c
            .verify_against(&statement("Count a different family"), None)
            .unwrap());
        let v = match &c.proof.answer {
            Answer::Count { count } => count,
            Answer::Value { value } => value,
            _ => panic!(),
        };
        assert_eq!(v, value);
        let explicit = Manifest::from_value(&json!(d.inferred.unwrap()))
            .unwrap()
            .discover(DEFAULT_BUDGET)
            .unwrap();
        assert_eq!(explicit.compiled, d.compiled);
        assert_eq!(explicit.result.work, d.result.work);
        assert!(m.discover(0).unwrap().certificate().is_none());
    }
}

#[test]
fn no_changed_symmetry_domain_or_order_may_disappear() {
    for s in [
        "How many green and green edge colorings of the complete graph on 4 labeled vertices have no monochromatic complete subgraph on 3 vertices? The colors are distinguished.",
        "How many red and blue edge colorings of the complete graph on 5 labeled vertices have no monochromatic complete subgraph on 3 vertices? The colors are interchangeable.",
        "How many 3 by 3 arrays use each of the integers 1 through 10 once, with all rows and columns having one common sum? Count rotations and reflections as distinct arrays.",
        "How many 3 by 3 matrices with entries -1, 0, 1 have every row sum and column sum equal to 1 and every initial partial sum in each row (from the right) and column (from the top) in {0,1}? Count labeled arrays.",
        "How many domino tilings cover a fixed 4 by 4 grid of unit cells using horizontal or diagonal dominoes, without overlap or gaps?",
        "What is the maximum number of ones in a 3 by 2 binary matrix if no two columns have ones in the same three rows?",
        "Select triples from a six-element set. Every pair of chosen triples must intersect and some element may be in every chosen triple. What is the largest possible family?",
        "On a labeled 4 by 4 chessboard place 3 indistinguishable queens so that none attack. How many placements are there, counting rotations and reflections separately?",
        "Five named teams play twice per pair with no draws. How many assignments of wins give every team exactly two wins?",
        "Arrange two copies of each number from 1 to 4 in a row. Exactly k terms must lie strictly between the two occurrences of k. How many rows are possible when reversals are identified?",
    ] {
        assert_eq!(statement(s).compile().unwrap(),s);
    }
}
