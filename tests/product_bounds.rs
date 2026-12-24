use nietslov::{
    api, execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none(), "{q}");
    c
}

#[test]
fn signs_and_shifts_are_preserved() {
    let req = &api::specification("construct").unwrap()["product_example"];
    let result = execute(req).unwrap();
    let c = solved(req["problem"].as_str().unwrap());
    assert_eq!(json!(c), result["certificate"]);
    assert_eq!(result["trials"][0]["index"]["bounds"], json!([6, 1]));
    assert_eq!(result["answer"]["count"], "1");
    let mut points = solved("Solve (x-3)*(y-4)=-6 over nonnegative integers");
    assert_eq!(
        json!(points.answer)["points"],
        json!([[0, 6], [1, 7], [2, 10], [5, 1], [6, 2], [9, 3]])
    );
    let Answer::Points { points: rows, .. } = &mut points.answer else {
        unreachable!()
    };
    rows.pop();
    assert!(!points.verify());
    assert!(points.lean_source().is_err());
}

#[test]
fn a_factor_cannot_hide_a_free_coordinate_or_an_extra_term() {
    for s in [
        "x*y=0",
        "(x-1)*(y-2)=0",
        "x*y+x=0",
        "x*y=7; z=z",
        "x*y-x*z=1",
        "x*y*z=6",
        "x=1; y*z+2*w=3",
    ] {
        let q = format!("Count {s} over nonnegative integers");
        assert!(discover(&q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
    // Here every divisor of the right side is tried in place of a bound.
    for (s, n) in [("x*y+x^2=9", "2"), ("x*y=4294967296", "33")] {
        let c = solved(&format!("Count {s} over nonnegative integers"));
        assert_eq!(json!(c.answer)["count"], n, "{s}");
    }
    let mut c = solved("Count x*y=6; y*z=4 over nonnegative integers");
    assert_eq!(json!(c.answer)["count"], "2");
    c.problem = c
        .problem
        .replace("y*z=4", "y*z=0;z=z")
        .replace("x*y=6", "x*y=0");
    assert!(!c.verify());
    // The product (x+1)(y+1)=0 supplies no bound. In the expanded
    // equation the two pure terms bound both axes independently.
    let mut empty = solved("Count x*y+x+y= -1 over nonnegative integers");
    assert_eq!(json!(empty.answer)["count"], "0");
    empty.answer = Answer::Count { count: "1".into() };
    assert!(!empty.verify());
    assert_eq!(
        json!(solved("Count x*y=0; x+y=4 over nonnegative integers").answer)["count"],
        "2"
    );
}

#[test]
fn products_bound_existing_observations() {
    let c = solved("Image x+y given x*y=6 over nonnegative integers");
    assert_eq!(json!(c.answer)["values"], json!(["5", "7"]));
    let c = solved("Determine x*y given (x-2)*(y+1)=4; y=1 over nonnegative integers");
    assert_eq!(json!(c.answer)["value"], "4");
    assert_eq!(
        json!(solved("Count 3*x*y=5 over nonnegative integers").answer)["count"],
        "0"
    );
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rederives_the_product_from_the_original_equation() {
    for q in [
        "Count x*y+x+y= -1 over nonnegative integers",
        "Count 2*x*y+5*x-3*y=11 over nonnegative integers",
        "Solve (x-3)*(y-4)=-6 over nonnegative integers",
        "Image x+y given x*y=6 over nonnegative integers",
        "Count x*y=12; y*z=8 over nonnegative integers",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap(), "{q}");
    }
}
