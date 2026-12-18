use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let text = d
        .interpretation
        .unwrap_or_else(|| panic!("no interpretation for {q}"));
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    let replay = discover(&text, d.work);
    assert!(replay.interpretation.is_none());
    assert_eq!(replay.certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn nested_quantities_and_equations_share_conjunctions() {
    for (q, v) in [
        (
            "If the sum of m and n is 18, what is twice the sum of m and n?",
            "36",
        ),
        ("Suppose that a+b=9. Find the square of (a+b).", "81"),
        (
            "If a is the sum of 3 and 5 and b equals twice a, find the quotient of b and 4.",
            "4",
        ),
        (
            "Let p be 3 and q be 5. Find the cube of the sum of p and q.",
            "512",
        ),
        ("A number plus 11 is 5. What is the number?", "-6"),
        ("If twice a number is 14, find the number.", "7"),
        (
            "What is the product of the sum of 4 and 1 and the sum of 5 and 7?",
            "60",
        ),
        ("Calculate 3 times (8 minus 1) divided by 2.", "21/2"),
        ("What percentage of 45 is 12?", "80/3"),
        ("What fraction of 9 is 15?", "5/3"),
        ("18 is 30% of what number?", "60"),
        (r"Given that \(u+v=5\), what is \((u+v)^2\)?", "25"),
        ("Let $s=3$, $t=4$. Find $s^2+t^2$.", "25"),
    ] {
        assert_eq!(json!(solved(q).answer)["value"], v, "{q}");
    }
}

#[test]
fn distinguish_complete_solutions_from_observations() {
    let q = "Solve for u: 4u^2=25";
    let c = solved(q);
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(result["interpretation"], "Solve 4u^2=25");
    assert_eq!(json!(c.answer)["roots"], json!([["-5/2", 1], ["5/2", 1]]));
    assert_eq!(solved("Solve the equation 4u^2=25 for u").answer, c.answer);
    assert_eq!(
        solved("Find the zeros of the polynomial 4u^2-25").answer,
        c.answer
    );
    let mut fake = c;
    for altered in [
        "Solve for t: 4u^2=25",
        "Solve for u: 4u^2=25 over 0..3",
        "Solve for u: 4u^2=25 and u=1",
    ] {
        fake.problem = altered.into();
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
}

#[test]
fn ambiguity_and_qualifications_are_not_discarded() {
    for q in [
        "What percent of 0 is 0?",
        "What fraction of 0 is 1?",
        "What percent of p is 1?",
        "What is twice 3 + 5?",
        "Find the square of a+b given that a+b=3",
        "What is the quotient of 4 and 2 and 1?",
        "Given that x is 2 and x is 4, find twice x.",
        "If the sum of x and y is 8, what is the product of x and y?",
        "A number plus a number is 12. What is the number?",
        "If z is 2 and a number is 3, find the number.",
        "Let x be 6. Find the square of x and give a proof.",
        "Let x be 2. Find twice x such that x is even.",
        "Let x be 2 and y be 6. What is their sum?",
        "If x is 3, find twice x in inches.",
        "If x is 3, find x given x=4.",
        "Solve for x: x+y=4 and y=3",
        "Solve for x: y=1",
        "Solve for y: 2y=4 using a graph",
        "Solve for y: 2y=4 over the positive rationals",
        "Find the zeros of x^2+y^2",
        "Find the zeros of t^2-4 rounded up",
        r"If \(a=1$, find a.",
        "Solve for t: $t=2$3",
        "Solve x=2$; $x=3",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_the_interpreted_goals() {
    for q in [
        "If the sum of m and n is 18, what is twice the sum of m and n?",
        "What percent of 45 is 12?",
        "Find the zeros of the polynomial t^2-6t+8.",
        "A number minus 3 is 4. What is the number?",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap(), "{q}");
    }
}
