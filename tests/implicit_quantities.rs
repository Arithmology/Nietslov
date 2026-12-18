use nietslov::{
    api, execute,
    goal::{discover, discover_direct, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

const RECIPROCALS:&str="Two distinct positive numbers have an arithmetic mean of 13 and a geometric mean of 12. What is the sum of their reciprocals?";
const CONDITIONAL: &str = "If x+y=26 and x*y=144, what is 1/x+1/y?";

fn solve(q: &str, expected: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(json!(c.answer)["value"], expected, "{q}");
    assert_eq!(q, c.problem);
    assert!(c.verify(), "{q}");
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, 0).certificate.is_none());
    if let Some(text) = d.interpretation {
        assert_eq!(
            discover(&text, DEFAULT_BUDGET).certificate.unwrap().answer,
            c.answer
        );
        if !d.clauses.is_empty() {
            let mut rows = vec![];
            let mut at = 0;
            for part in d.clauses {
                assert!(matches!(
                    q[at..part.start].trim(),
                    "" | "and" | "," | "." | ";"
                ));
                assert!(!q[part.start..part.end].trim().is_empty());
                rows.extend(part.statements);
                at = part.end;
            }
            assert!(matches!(q[at..].trim(), "" | "?" | "."));
            assert_eq!(format!("Model {}", rows.join("; ")), text);
        }
    }
    c
}

#[test]
fn infer_the_relation_in_either_direction() {
    for (q,v) in [
        (RECIPROCALS,"13/72"),
        ("Two positive numbers have an arithmetic mean of 10 and a harmonic mean of 6.4. Find their geometric mean.","8"),
        ("Two positive numbers have an arithmetic mean of 10 and a geometric mean of 8. Find their harmonic mean.","32/5"),
        ("The geometric mean of two positive numbers is 6 and their sum is 13. Find their harmonic mean.","72/13"),
        ("Two numbers have a range of 6 and an average of 9. What is their product?","72"),
        ("Two numbers have a mean of 9 and a population variance of 9. Find their range.","6"),
        ("The mean of 3, 5 and x is 10. What is x?","22"),
        ("The sum of the squares of x and y is 25. The sum of x and y is 7. What is the product of x and y?","12"),
        ("If the average of 6, 8, 10 and a number is 9, what is the number?","12"),
        ("What is the geometric mean of 1, 8 and 27?","6"),
        ("Find the harmonic mean of 2, 3 and 6.","3"),
        ("Find the root mean square of 1 and 7.","5"),
        ("The sum of three positive integers is 6. Their product is 6. Find the product of their reciprocals.","1/6"),
        ("Two positive numbers have a sum of 14 and a product of 48. Determine the mean of their reciprocals.","7/48"),
        ("Two positive numbers have a sum of 14 and a product of 48. Determine the geometric mean of their squares.","48"),
    ]{solve(q,v);}
}

#[test]
fn composition_proves_definedness_across_all_branches() {
    assert!(discover_direct(CONDITIONAL, DEFAULT_BUDGET)
        .certificate
        .is_none());
    let c = solve(CONDITIONAL, "13/72");
    assert!(c.composition.is_some());
    assert!(c.lean_source().unwrap().contains("≠ 0"));
    solve("If x+y=6, find the reciprocal of (x+y).", "1/6");
    solve(
        "If x+y=11 and x*y=28, find the absolute value of (x-y).",
        "3",
    );
    solve("Determine x/y given x^2=4; y=x", "1");
    let image = discover("Image 1/x given x^2=9", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    assert!(image.verify());
    assert_eq!(json!(image.answer)["values"], json!(["-1/3", "1/3"]));
}

#[test]
fn unknowns_and_guards_never_authorize_dropping_conditions() {
    for q in [
        "Image 1/x given x^2=x",
        "Determine 0*(1/x) given x^2=x",
        "Determine x/x given x^2=x",
        "Image 1/(x-y) given x+y=2 over 0..2",
        "If x^2=9, find the reciprocal of x.",
        "If x+y=0, find the reciprocal of (x+y).",
        "If x+y=0, find the reciprocal of (x+y) when x=3.",
        "If x=3 and y=6, find the quotient of y and x in meters.",
        "Two positive numbers have an arithmetic mean of 3 and a geometric mean of 4. Find their sum.",
        "Two positive numbers have an arithmetic mean of 5 and a geometric mean of -4. Find their product.",
        "Two nonnegative numbers have a product of 0. Find the sum of their reciprocals.",
        "Two numbers have an average of 5. Find the sum of their reciprocals.",
        "Two positive numbers have a sum of 5. Find their geometric mean.",
        "Two positive numbers have a product of 7. Find their geometric mean.",
        "Two real numbers have a population standard deviation of -3 and a mean of 4. Find their product.",
        "The average of 1, a number and a number is 7. What is the number?",
        "The average of 1, x and y is 7. What is x?",
        "The mean of 4, 8 and x is 7. Find x and show all steps.",
        "The mean of 4, 8 and x is 7. Find x in inches.",
        "Let x be a real number. The mean of x and y is 6. Find x+y.",
        "The mean of 3, x and y is 5. Their product is 6. Find x+y.",
        "What is the harmonic mean of 1 and 0?",
    ]{assert!(discover(q,DEFAULT_BUDGET).certificate.is_none(),"{q}");}
}

#[test]
fn source_and_requested_quantity_are_replayed() {
    let spec = api::specification("construct").unwrap();
    let result = execute(&spec["implicit_example"]).unwrap();
    let c = solve(RECIPROCALS, "13/72");
    assert_eq!(result["certificate"], json!(c));
    let reading = result["interpretation"].as_str().unwrap();
    assert_eq!(reading.matches("real aux").count(), 1);
    for (mut bad, new) in [
        (c, RECIPROCALS.replace("sum of", "product of")),
        (
            solve(CONDITIONAL, "13/72"),
            CONDITIONAL.replace("1/y", "2/y"),
        ),
        (
            solve("Determine x/x given x^2=1", "1"),
            "Determine x/x given x^2=x".to_owned(),
        ),
    ] {
        bad.problem = new;
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_replays_the_complete_target() {
    for q in [
        RECIPROCALS,
        CONDITIONAL,
        "Image 1/x given x^2=9",
        "Image 1/(x+y) given x+y=4 over 0..4",
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap(), "{q}");
    }
}
