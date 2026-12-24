use nietslov::{
    execute,
    goal::{discover, Certificate, Goal, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, v: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    assert_eq!(d.goal, Some(Goal::Measure), "{q}");
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert!(c.verify());
    let a = json!(c.answer);
    assert_eq!(a.get("count").or_else(|| a.get("value")).unwrap(), v);
    assert!(discover(q, d.work - 1).certificate.is_none());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    c
}

#[test]
fn keep_multiplicity_and_order_separate() {
    let mut c = solved("Space draw x,y from [5,1,1]; probability x<y", "1/3");
    c.problem = c.problem.replace("draw", "pick");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
    solved("Space pick x,y from [5,1,1]; probability x<y", "0");
    solved("Space x,y in [5,1,1]; probability x<y", "2/9");
    solved("Space draw x,y from [5,1,1]; probability x=y", "1/3");
    solved(
        "Space draw x,y from [5,1,1]; draw a,b from 1..4; count",
        "72",
    );
    solved("Space draw x,y from [1]; count", "0");
    solved("Space pick x,y from [1]; sum x+y", "0");
    solved("Space x in [9,5,5,5,5,1]; minimum x", "1");
    solved("Space x in [9,5,5,5,5,1]; maximum x", "9");
}

#[test]
fn preserve_every_filter_and_field() {
    solved(
        "Space y in -2..2; x in 1..3; where y^2=1; where (x=2 | x=1) & y>0; expectation x*y",
        "3/2",
    );
    solved(
        "Space x in 0..4; let z=x^2; probability z=1 | z=4 & x>3",
        "1/5",
    );
    solved(
        "Space x in 0..4; let z=x^2; probability (z=1 | z=4) & x>3",
        "0",
    );
    solved(
        "Space k in 0..3; R:Rectangle; R.width=k; R.height=k+1; expectation R.area",
        "20/3",
    );
    solved("Space x,y in 1..5; where x+y=6; find (x+y)/2", "3");
    solved("Space x,y in 1..3; where x=y; probability x=y", "1");
    solved(
        "Space type Pair(u:real,v:real)=v=2*u; T:Pair; a in 1..4; T.u=a; sum T.v",
        "20",
    );
}

#[test]
fn no_probability_without_a_defined_space() {
    for q in [
        "Space draw a,b from [1]; probability a=b",
        "Space x in 1..2; where x>3; minimum x",
        "Space x in 1..2; find x",
        "Space x in 1..2; y:real; find x",
        "Space x in 1..2; R:Rectangle; R.width=x; find x",
        "Space x in [2]; probability (x=1)*2",
        "Space x in [1]; probability 2*(x=2)",
        "Space x in [1]; probability 0<x<2",
        "Space x in [1]; probability x=1 |",
        "Space x in [1]; where (x=1; count",
        "Space x in [0]; let y=y; where y=1; find y",
        "Space x in [0]; let z=t; let t=3; find z",
        "Space x in 1..2; let x=2; expectation x",
        "Space x,x in 1..3; sum x",
        "Space x in 3..1; sum x",
        "Space x in 0..64; count",
        "Space x in []; count",
        "Space a,b,c,d,e,f,g,h,q in [1]; count",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert!(d.certificate.is_none(), "{q} {d:?}");
    }
}

#[test]
fn reuse_a_state_only_when_continuations_agree() {
    let q = "Space a,b,c,d,e,f,g,h in 1..6; probability a+b+c+d+e+f+g+h=28";
    let c = solved(q, "7553/93312");
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    let index = &result["trials"][0]["index"];
    assert_eq!(index["count"], "1679616");
    assert_eq!(index["states"], 189);
    assert_eq!(result["work"], 888);
    // Too many choices to list, so the proof shares the same states.
    assert!(c.lean_source().unwrap().contains("Nietslov.Table"));
    solved("Space a,b,c,d,e,f,g,h in 1..64; count", "281474976710656");
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_ordinary_position_enumeration() {
    for (q, v) in [
        (
            "Space y in -2..2; x in 1..3; where y^2=1; where (x=2 | x=1) & y>0; expectation x*y",
            "3/2",
        ),
        ("Space draw a,b from [1,1,2,3]; probability a=b", "1/6"),
        (
            "Space k in 0..3; R:Rectangle; R.width=k; R.height=k+1; expectation R.area",
            "20/3",
        ),
        ("Space pick x,y from [1]; count", "0"),
        ("Space x in 1..3; y in 1..2; maximum (x+y)/3", "5/3"),
        (
            "Space a,b,c,d,e,f,g,h in 1..6; probability a+b+c+d+e+f+g+h=28",
            "7553/93312",
        ),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap());
    }
}
