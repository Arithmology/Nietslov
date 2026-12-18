use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, v: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let mut end = 0;
    let mut rows = vec![];
    for clause in &d.clauses {
        let join = q[end..clause.start].trim();
        assert!(matches!(join, "" | "," | "." | ";" | "and"));
        assert!(!q[clause.start..clause.end].trim().is_empty());
        rows.extend(clause.statements.clone());
        end = clause.end;
    }
    assert!(matches!(q[end..].trim(), "?" | "." | ""));
    let model = format!("Model {}", rows.join("; "));
    assert_eq!(d.interpretation, Some(model.clone()));
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(json!(c.answer)["value"], v);
    assert_eq!(
        discover(&model, d.work).certificate.unwrap().answer,
        c.answer
    );
    let no_work = discover(q, 0);
    assert_eq!(no_work.interpretation, d.interpretation);
    assert!(no_work.certificate.is_none());
    c
}

#[test]
fn coordination_has_distinct_scopes() {
    for (q,v) in [
        ("  Two numbers have a sum of 18 and a product of 65. Find the sum of their squares? ","194"),
        ("The product of two positive integers is 65. Their sum is 18. Find the square of their sum.","324"),
        ("Let p and q be real numbers. If p+q=9 and p*q=20, find the sum of the cubes of q and p.","189"),
        ("Let m, n and t be numbers. t=5. The sum of m and n is 4. Find the mean of m and n.","2"),
    ]{solved(q,v);}
    let q = "Let x be a positive number. If x^2=9, find x.";
    let mut c = solved(q, "3");
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(
        result["clauses"][0],
        json!({"start":0,"end":26,"statements":["positive x"]})
    );
    c.problem = q.replace("positive", "real");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
}

#[test]
fn preserve_the_observation_and_direction() {
    solved("Let B=(8,10) and C=(7,8). Let A be a point. If C is the midpoint of A and B, what is the x-coordinate of A?", "6");
    solved("A quadratic polynomial f satisfies f(-1)=7, f(0)=3 and f(1)=5. Find the coefficient of x^2 in f(x).","3");
    let d = discover(
        "A quadratic polynomial f satisfies f(-1)=7, f(0)=3. Find the coefficient of x^2 in f(x).",
        DEFAULT_BUDGET,
    );
    assert!(d.interpretation.unwrap().ends_with("find f[2]"));
    assert!(d.certificate.is_none());
}

#[test]
fn reject_binding_and_scope_guesses() {
    for q in [
        "Let x, y and z be numbers. z=2. The sum of x and y is 7 and their product is 12. Find x*y.",
        "The sum of three numbers x, y and z is 12. The sum of x and y equals their mean. Find z.",
        "Let x be a number. The sum of x and 1,234 is 1235. Find x.",
        "Let x be a number. If x=2, find 1/2x.",
        "Let x and y be numbers. Their sum is 12 and a product of 35. Find their mean.",
        "Two numbers have a sum of 12 and a product of 35. Find their sum and prove it.",
        "Two numbers have a sum of 12 and a product of 35. Find their sum in yards.",
        "Let x and y be positive integers. If x*y=6, find the product of x and z.",
        "Let x and y be positive integers. If x*y=6, find both integers.",
        "Let x and y be positive integers. If x*y=6, find their product and their sum.",
        "Let f be a polynomial of degree at most 2. If f(0)=1 and f(1)=4, find the leading coefficient of f.",
        "Let P=(2,3) and Q=(10,5). M is the midpoint of P and Z. Find the x-coordinate of M.",
        "Let x and y be three numbers. If x+y=5, find their sum.",
        "Let A=(2,6). What is the y-coordinate of A rounded up?",
    ]{
        let d=discover(q,DEFAULT_BUDGET);
        assert!(d.interpretation.is_none()&&d.certificate.is_none(),"{q} {d:?}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn originals_replay_in_lean() {
    for (q, v) in [
        (
            "Two numbers have a sum of 18 and a product of 65. Find the sum of their squares.",
            "194",
        ),
        (
            "Let P=(7,6) and Q=(4,2). What is the distance between P and Q?",
            "5",
        ),
        (
            "A quadratic polynomial f satisfies f(-1)=7, f(0)=3 and f(1)=5. Find f(4).",
            "47",
        ),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap());
    }
}
