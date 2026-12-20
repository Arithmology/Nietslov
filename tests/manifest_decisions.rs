use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn satisfy_the_original_objective_and_bind_the_proof() {
    let cases = [
        ("Assign each of 3 distinct goods to one of 2 agents. Their additive values in item order are (3,2,5), (6,0,7). Find the greatest product of their 2 total values.","42"),
        ("2 sources with supplies (6,3) must serve 3 destinations with demands (4,2,3). The unit cost rows are (13,11,7), (15,7,6). Shipments are nonnegative real quantities. Find the least total cost.","86"),
        ("The sites (4,5), (-1,2), (5,-5) have respective loads (5,3,6). Place depots at exactly 1 sites. Assign each site to a single depot. Minimize total load times Manhattan distance.","90"),
        ("Cities are numbered 0 through 3. The cost from p to a different q is 11 plus the least nonnegative residue of 4p²+14pq+8q²+10 modulo 21. Find the cheapest directed cycle visiting every city exactly once.","70"),
        ("A single machine executes jobs 0 through 3 one at a time without interruption or idle time from time zero. Durations are (5,4,5,1) and weights are (7,7,3,2). The first member must precede the second in each pair (3,2). Minimize the sum of weight times completion time.","152"),
    ];
    for (s, value) in cases {
        let m = statement(s);
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        let c = d.certificate().expect(s);
        assert!(c.verify_against(&m, None).unwrap());
        assert!(!c
            .verify_against(&statement("Add a new restriction"), None)
            .unwrap());
        let explicit = Manifest::Declared(Box::new(d.inferred.unwrap()))
            .discover(DEFAULT_BUDGET)
            .unwrap();
        assert_eq!(explicit.compiled, d.compiled);
        assert_eq!(explicit.result.work, d.result.work);
        let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
        assert_eq!(a["answer"]["value"], value);
        assert!(m.discover(0).unwrap().certificate().is_none());
    }
}

#[test]
fn decline_shape_objective_and_domain_changes() {
    for s in [
        "Assign each of 3 distinct goods to one of 3 agents. Their additive values in item order are (3,2,5), (6,0,7). Find the greatest product of their 2 total values.",
        "Assign each of 3 distinct goods to one of 2 agents. Their additive values in reverse order are (3,2,5), (6,0,7). Find the greatest product of their 2 total values.",
        "2 sources with supplies (6,3) must serve 3 destinations with demands (4,2,3). The unit cost rows are (13,11,7), (15,7,6). Shipments are strictly positive real quantities. Find the least total cost.",
        "2 sources with supplies (6,3) must serve 3 destinations with demands (4,2,3). The unit cost columns are (13,11,7), (15,7,6). Shipments are nonnegative real quantities. Find the least total cost.",
        "The sites (4,5), (-1,2), (5,-5) have respective loads (5,3,6). Place depots at exactly 1 sites. Assign each site to a single depot. Minimize total load times Euclidean distance.",
        "The sites (4,5), (-1,2), (5,-5) have respective loads (5,3,6). Place depots at at most 1 sites. Assign each site to a single depot. Minimize total load times Manhattan distance.",
        "Cities are numbered 0 through 3. The cost from p to a different q is 11 plus the least nonnegative residue of 4p²+14pq+8q²+10 modulo 21. Find the cheapest undirected cycle visiting every city exactly once.",
        "Cities are numbered 0 through 3. The cost from p to a different q is 11 plus the least nonnegative residue of 4p²+14pq+8q²+10 modulo 21. Find the cheapest directed path visiting every city exactly once.",
        "A single machine executes jobs 0 through 3 one at a time without interruption or idle time from time zero. Durations are (5,4,5,1) and weights are (7,7,3,2). The first member must follow the second in each pair (3,2). Minimize the sum of weight times completion time.",
        "A single machine executes jobs 0 through 3 one at a time without interruption or idle time from time zero. Durations are (5,4,5,1) and weights are (7,7,3,2). The first member must precede the second in each pair (3,2). Minimize the sum of weight times start time.",
    ] {
        assert_eq!(statement(s).compile().unwrap(),s);
    }
}

#[test]
fn optimization_requires_the_requested_witness_even_with_ties() {
    for (goal, value) in [("minimizer", "5"), ("maximizer", "29")] {
        let m=Manifest::from_value(&json!({"version":1,"unknowns":{"x":"-2..3","y":"0..5"},"constraints":["x+y=3"],"goal":{(goal):"x^2+y^2"}})).unwrap();
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        let mut c = d.certificate().unwrap();
        assert!(c.verify_against(&m, None).unwrap());
        let nietslov::goal::Answer::Extremum {
            value: v, example, ..
        } = &mut c.proof.answer
        else {
            panic!("missing optimizer")
        };
        assert_eq!(v, value);
        let x = example["x"].parse::<i32>().unwrap();
        let y = example["y"].parse::<i32>().unwrap();
        assert_eq!(x + y, 3);
        assert_eq!((x * x + y * y).to_string(), value);
        example.remove("x");
        assert!(!c.verify_against(&m, None).unwrap());
        assert!(m
            .discover(d.result.work - 1)
            .unwrap()
            .certificate()
            .is_none());
    }
}

#[test]
fn a_pair_of_disjoint_cycles_is_not_a_tour() {
    let m=statement("Cities are numbered -2 through 1. The cost from a to a different b is 3 plus the least nonnegative residue of a²+2ab+b² modulo 1. Find the cheapest directed cycle visiting every city exactly once.");
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = d.certificate().unwrap();
    assert!(c.verify_against(&m, None).unwrap());
    assert!(m
        .discover(d.result.work - 1)
        .unwrap()
        .certificate()
        .is_none());
    let nietslov::goal::Answer::Extremum { value, example, .. } = &mut c.proof.answer else {
        panic!("missing edges")
    };
    assert_eq!(value, "12");
    for (name, v) in example.iter_mut() {
        *v = usize::from(matches!(name.as_str(), "e0t1" | "e1t0" | "e2t3" | "e3t2")).to_string();
    }
    assert!(!c.verify_against(&m, None).unwrap());
}

#[test]
fn decline_ambiguous_capacity_duplicate_sites_and_unrepresentable_coefficients() {
    for s in [
        "2 sources with supplies (7,3) must serve 3 destinations with demands (4,2,3). The unit cost rows are (13,11,7), (15,7,6). Shipments are nonnegative real quantities. Find the least total cost.",
        "The sites (4,5), (-1,2), (4,5) have respective loads (5,3,6). Place depots at exactly 2 sites. Assign each site to a single depot. Minimize total load times Manhattan distance.",
        "Cities are numbered 0 through 3. The cost from p to a different q is 11 plus the least nonnegative residue of p^100+8q modulo 21. Find the cheapest directed cycle visiting every city exactly once.",
        "Cities are numbered 0 through 3. The cost from p to a different q is 11 plus the least nonnegative residue of 3p+8q modulo 0. Find the cheapest directed cycle visiting every city exactly once.",
        "Cities are numbered 0 through 70. The cost from p to a different q is 11 plus the least nonnegative residue of p²+q modulo 7. Find the cheapest directed cycle visiting every city exactly once.",
    ] {
        assert_eq!(statement(s).compile().unwrap(),s);
    }
}
