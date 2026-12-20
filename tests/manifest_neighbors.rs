use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

fn check(m: &Manifest, expected: &str) {
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let c = d.certificate().expect("expected an exact observation");
    assert!(c.verify_against(m, None).unwrap());
    assert!(!c
        .verify_against(&statement("Drop one edge."), None)
        .unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    let ans = &a["answer"];
    assert_eq!(ans.get("value").unwrap_or(&ans["count"]), expected);
}

#[test]
fn edge_order_and_direction_preserve_a_proper_coloring() {
    for edges in ["ma,aE,EU,Um", "mU,UE,Ea,am"] {
        let q=format!("Choose uniformly among proper colorings with colors 0,2,3,7 of a labeled quadrilateral with edges {edges}. Given that the sum of the four color labels is even, what is the probability that m and E have the same color or a and U have the same color, including both?");
        check(&statement(&q), "7/13");
    }
}

#[test]
fn borders_and_periodic_neighbors_are_different() {
    let head="Choose a subset of a 2 by 3 array of sites uniformly among all subsets containing no horizontal or vertical nearest neighbors. Include the empty set and use open boundaries.";
    for (ask, y) in [
        ("How many such subsets are there?", "17"),
        ("What is the expected number of chosen sites?", "28/17"),
        ("What is the expected number of unchosen sites?", "74/17"),
    ] {
        check(&statement(&format!("{head} {ask}")), y);
    }
    check(&statement("Choose uniformly among 1 by 3 height arrays with rows (E,m,N), each entry in {-1,0,1}, total height 0, m<N and sum of squared differences across the 2 horizontal and vertical unit edges at most 9. What is the probability that E is strictly higher than each of its neighbors and m strictly lower than each of its neighbors?"),"2/3");
    for shape in ["3 by 4", "4 by 3"] {
        check(&statement(&format!("Orient every edge of the labeled {shape} periodic square grid so that two arrows enter and two leave at every vertex. How many orientations are possible?")),"548");
    }
}

#[test]
fn grouping_does_not_change_the_sum_or_its_limits() {
    let terms = (1..=60)
        .map(|i| format!("(z({i}))"))
        .collect::<Vec<_>>()
        .join("+");
    let model = |s: &str| {
        serde_json::from_value::<Manifest>(json!({"version":1,"unknowns":{"z":{"type":"function","from":"1..60","to":"0..1"}},"goal":{"expectation":s}})).unwrap()
    };
    for expr in [
        terms.clone(),
        format!("({terms})"),
        "sum(i in 1..60: z(i))".into(),
    ] {
        check(&model(&expr), "30");
    }
    for expr in [
        format!("({terms}"),
        format!("({terms})+"),
        format!("({terms}+())"),
        format!("{}z(1){}", "(".repeat(55), ")".repeat(55)),
    ] {
        assert!(model(&expr)
            .discover(DEFAULT_BUDGET)
            .map_or(true, |d| d.certificate().is_none()));
    }
}

#[test]
fn invalid_topology_or_unsupported_words_do_not_infer() {
    for s in [
        "Choose uniformly among 1 by 3 height arrays with rows (A,B,C), each entry in {0,1,2}, total height 3, A<B. What is the probability that A and C have the same color?",
        "Choose uniformly among proper colorings with colors 0,1,2 of a labeled graph with edges AB,BC. What is the probability that A is strictly higher than each of its neighbors?",
        "Orient every edge of the labeled 2 by 3 periodic square grid so that two arrows enter and two leave at every vertex. How many orientations are possible?",
        "Choose a subset of a 2 by 3 square array of sites uniformly among all subsets containing no horizontal or vertical nearest neighbors. Include the empty set and use open boundaries. How many such subsets are there?",
        "Choose uniformly among proper colorings with colors 0,1,2 of a labeled hexagon with edges AB,BC,CA,DE,EF,FD. What is the probability that A and D have the same color?",
        "Choose uniformly among proper colorings with colors 1,3,5 of a labeled triangle with edges AB,BC,CA and chords AX. What is the probability that A and C have the same color?",
        "Choose uniformly among proper colorings with colors 1,2,3 of a labeled graph with edges AB,BC,CA,BA. What is the probability that A and C have the same color?",
        "Choose uniformly among proper colorings with colors 1,2,3 of a labeled graph with edges AB,BC,CA. What is the probability that A and C have the same color or A and B have the same color, excluding both?"
    ] {
        assert_eq!(statement(s).compile().unwrap(),s);
    }
}
