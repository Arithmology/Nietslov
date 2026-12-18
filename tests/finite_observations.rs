use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn lists_compose_and_preserve_multiplicity() {
    for (q, v) in [
        ("Determine median(x,2,3) given x=1", "2"),
        ("Find the average of 6, 6, and -9", "1"),
        ("Evaluate mean(median(-3,4,0,2), range(7,3,7,-1))", "9/2"),
        ("Find the median of [4, -2, 4, 8, 1]", "4"),
        ("Compute max(-2/7,1/3)-min(2,-3/5)", "14/15"),
        ("Find the population variance of 1, 1 and 4", "2"),
        ("What is the sample variance of 1, 1 and 4?", "3"),
        ("Evaluate pvar(45)", "0"),
        ("Find the sum of squares of 3, 4 and 5", "50"),
        ("Find the product of -4, 2, and 7", "-56"),
        ("Let f(t)=mean(t,t+2). Find f(f(4))", "6"),
        ("Evaluate dot([2,5],[mean(1,3),4])", "24"),
        (r"Evaluate $12.5\% \times 16$", "2"),
        ("What is 12.5% of 16?", "2"),
        ("Compute 35% of 80 + 20% of 15", "31"),
        ("Find the mean of 10%, 15% and 35%.", "1/5"),
        ("If x+y=10, what is the mean of x, y, and 2?", "4"),
    ] {
        assert_eq!(json!(solved(q).answer)["value"], v, "{q}");
    }
}

#[test]
fn the_same_input_form_feeds_different_representations() {
    let q = "Determine pvar(r,s,t) given r-s=2; s-t=2";
    let c = solved(q);
    let response = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(json!(c), response["certificate"]);
    assert_eq!(response["answer"]["value"], "8/3");
    assert_eq!(response["trials"][0]["parameters"], 1);

    let mut fake = c;
    for altered in [
        q.replace("pvar", "svar"),
        q.replace("r-s=2", "r-s=1"),
        q.replace("r,s,t", "r,r,t"),
    ] {
        fake.problem = altered;
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
    for (q, key, result) in [
        ("Solve 25% of x=13", "values", json!({"x":"52"})),
        ("Solve mean(a,7,10)=6", "values", json!({"a":"1"})),
        (
            "Solve product(z-5,z+4)=0",
            "roots",
            json!([["-4", 1], ["5", 1]]),
        ),
        (
            "Determine dot([25%,75%],[r,s]) given r+3s=48",
            "value",
            json!("12"),
        ),
        ("Count sumsq(r,s)=25 over 0..5", "count", json!("4")),
        ("Sum mean(k,k+2) for k=0..2", "value", json!("6")),
    ] {
        assert_eq!(json!(solved(q).answer)[key], result, "{q}");
    }
}

#[test]
fn all_orderings_match_exact_integer_controls() {
    for x in -2..=2 {
        for y in -2..=2 {
            for z in -2..=2 {
                let q = format!("Evaluate median({x},{y},{z})");
                let mid = x + y + z - x.min(y).min(z) - x.max(y).max(z);
                assert_eq!(json!(solved(&q).answer)["value"], mid.to_string());
            }
        }
    }
}

#[test]
fn a_convention_or_constraint_cannot_disappear() {
    for q in [
        "Find the variance of 3,7",
        "Find mean()",
        "Evaluate svar(5)",
        "Evaluate dot([2,3],[4])",
        "Find the median of 3, 4, and 5 rounded up",
        "Find the average of [1,2], [3,4]",
        "Find mean(1,,3)",
        "Find mean(3,)",
        "Evaluate min(1,1/0)",
        "Evaluate product(0,1/0)",
        "Find mean(4,2) and explain",
        "Determine mean(x,y) given x-y=3",
        "Find pvar(2,5) given y=1 and y=3",
        "Solve sum(x,y)=3 over 0..2 over the reals",
        "Find 17%5",
        "Find 3 % 4",
        "Evaluate 2%a",
        "Solve 4%z=1",
        "Evaluate max(1,2); x=1",
        "Compute arbitrary(2,3)",
        "Compute min(1,2,3) using a diagram",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rechecks_centered_deviations_and_order() {
    for q in [
        "Determine svar(r,s,t) given r-s=2; s-t=2",
        "Find the median of [4, -2, 4, 8, 1]",
        "Compute max(-2/7,1/3)-min(2,-3/5)",
        "Evaluate pvar(median(2,5,-4),4)",
        "Solve mean(a,7,10)=6",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap());
    }
}
