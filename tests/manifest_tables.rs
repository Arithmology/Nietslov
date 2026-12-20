use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.to_string(),
    }
}

#[test]
fn repeated_observations_keep_their_own_weights() {
    let s="Fit a real linear y=a+bx to the points (0,0), (0,4), (1,5) using weights 1,3,2 respectively. Find the minimum weighted sum of squared vertical errors.";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let d = r.inferred.clone().unwrap();
    assert_eq!(
        json!(d)["given"]["D"]["entries"],
        json!([[0, 0, 1], [0, 4, 3], [1, 5, 2]])
    );
    assert_eq!(
        Manifest::Declared(Box::new(d))
            .discover(DEFAULT_BUDGET)
            .unwrap()
            .compiled,
        r.compiled
    );
    let c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "12");
    assert!(c.verify_against(&m, None).unwrap());
    assert!(!c
        .verify_against(&statement(&s.replace("1,3,2", "3,1,2")), None)
        .unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
}
#[test]
fn negative_residuals_also_bound_the_uniform_error() {
    let m=statement("Over all real polynomials of degree at most one, minimize the largest absolute vertical error on the three points (-1,0), (0,-5), (1,0).");
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "5/2");
    assert!(c.verify_against(&m, None).unwrap());
}

#[test]
fn no_silent_omissions() {
    let s="Fit a real quadratic y=a+bx+cx^2 to the points (0,2), (1,4), (3,1) using weights 2,1,3 respectively. Find the minimum weighted sum of squared vertical errors.";
    let t="A real quadratic p(t)=u*t^2+v*t+w with u nonzero has second iterate p(p(t)) taking the values 4,5 at t=0,1 respectively. Find p(2).";
    for bad in [
        s.replace("cx","bx"),s.replace("cx","2x"),s.replace("bx","b"),s.replace("2,1,3","2,1"),s.replace("2,1,3","2,0,3"),
        s.replace("minimum","maximum"),s.replace("a+","x+"),t.replace("u nonzero","v nonzero"),t.replace("4,5","4,5,6"),
        t.replace("p(p(t))","p(t)"),
        "Polynomials p and q have degree at most one. For x=1,2 in order, p(x)+q(x) has values 4,5 and p(x)-q(x) has values 2. Find p(2).".into()
    ]{
        let r=statement(&bad).discover(DEFAULT_BUDGET).unwrap();
        assert!(r.inferred.is_none()&&r.certificate().is_none(),"{bad}");
    }
}
