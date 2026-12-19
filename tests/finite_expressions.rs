use nietslov::{
    api, execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, expected: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(
        matches!(&c.answer,Answer::Value{value}|Answer::Count{count:value} if value==expected),
        "{q} {:?}",
        c.answer
    );
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none(), "{q}");
    c
}

#[test]
fn weighted_operations_reuse_the_same_distribution() {
    let req = &api::specification("construct").unwrap()["finite_expression_example"];
    let result = execute(req).unwrap();
    let mut c = solved(req["problem"].as_str().unwrap(), "2");
    assert_eq!(json!(c), result["certificate"]);
    c.problem = c.problem.replace("max(", "min(");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
    solved(
        "Space draw a,b from [1,1,3,7]; expectation abs(a-b)",
        "10/3",
    );
    solved(
        "Space pick a,b,c from 1..8; where abs(a-b)>2 & abs(b-c)>2; count",
        "4",
    );
    solved("Space x,y in 1..3; probability gcd(x,y)=1", "7/9");
    solved("Space x in 1..3; sum 1/x", "11/6");
    solved("Space x,y in 1..3; expectation median(x,y)", "2");
    solved("Space x in -2..2; where abs(x)>=1; minimum abs(x)", "1");
    solved("Space x in 1..4; where x>1; maximum floor(x/2)", "2");
    solved("Space x in -2..2; where abs(x)=2; find abs(x)", "2");
    solved("Space x,y in 1..3; where x=y; probability abs(x-y)=0", "1");
}

#[test]
fn all_operands_must_be_defined_everywhere() {
    for s in [
        "Space x in 0..3; where x>0; sum 1/x",
        "Space x in 0..2; where x>=0 | mod(2,x)=1; count",
        "Space x in 1..4; sum sqrt(x)",
        "Space x in -2..2; sum mod(x,2)",
        "Space x in 0..2; sum 0*(1/x)",
        "Space x in 0..3; where abs(y)=1; count",
        "Space x in 0..2; max(x,1)=1; count",
        "Space x in 0..2; where abs(x)>5; expectation x",
        "Space x,x in 1..3; sum abs(x)",
        "Space x in 1..3; find abs(x-2)",
    ] {
        assert!(discover(s, DEFAULT_BUDGET).certificate.is_none(), "{s}");
    }
}

#[test]
fn the_number_of_scalar_evaluations_depends_on_the_distinct_operands() {
    let q = "Space a,b,c,d,e,f,g,h in 0..4; sum abs(a+b+c+d+e+f+g+h-16)";
    let d = discover(q, DEFAULT_BUDGET);
    assert!(d.work < 1000);
    let brute = (0..5_i32.pow(8))
        .map(|mut n| {
            let mut sum = 0;
            for _ in 0..8 {
                sum += n % 5;
                n /= 5;
            }
            (sum - 16).abs()
        })
        .sum::<i32>();
    solved(q, &brute.to_string());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rechecks_positions_and_domain_conditions() {
    for (q, v) in [
        (
            "Space draw a,b from [1,1,3,7]; expectation abs(a-b)",
            "10/3",
        ),
        (
            "Space x,y in 0..3; where mod(x+y,3)=1; expectation max(x,y)",
            "2",
        ),
        ("Space x in 1..3; sum 1/x", "11/6"),
        ("Space x,y in 1..3; probability gcd(x,y)=1", "7/9"),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap(), "{q}");
    }
}

#[test]
fn congruences_prune_only_with_total_operands() {
    let c=solved("Space a,b,c,d,e in 0..7; where a<b & b<c & c<d & d<e & mod(a+b+c+d+e,2)=1; sum a+2*b+3*c+4*d+5*e","1908");
    assert!(c.lean_source().is_ok());
    assert!(discover(
        "Space a,b in 0..5; where a>b & mod(a-b,2)=1; count",
        DEFAULT_BUDGET
    )
    .certificate
    .is_none());
}
