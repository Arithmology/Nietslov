use nietslov::goal::{discover, Answer, DEFAULT_BUDGET};
use serde_json::json;

#[test]
fn inspect_operands_before_spending_the_search_budget() {
    for problem in [
        "Find the sum of 1,000 and 2,000.",
        "What is the average of 1,000 and 2,000?",
        "Find the product of $1,001 and 2,002$.",
        "Determine the sum of 1,000 and x given x=7",
    ] {
        let d = discover(problem, DEFAULT_BUDGET);
        assert!(
            d.certificate.is_none() && d.interpretation.is_none(),
            "{problem}"
        );
        assert_eq!(d.work, 0);
    }
    for (problem, reading, value) in [
        (
            "Find the sum of 1000 and 2000.",
            "Find sum(1000,2000)",
            "3000",
        ),
        (
            "If x=4, find the sum of x and 1000.",
            "If x=4, find sum(x,1000)",
            "1004",
        ),
        ("Find the sum of [1,000].", "Find sum(1,000)", "1"),
        (
            "Find the determinant of [[1,100],[0,2]].",
            "Find det([[1,100],[0,2]])",
            "2",
        ),
    ] {
        assert_eq!(
            discover(problem, 0).interpretation.as_deref(),
            Some(reading)
        );
        let answer = discover(problem, DEFAULT_BUDGET).certificate.unwrap();
        assert_eq!(
            answer.answer,
            discover(reading, DEFAULT_BUDGET)
                .certificate
                .unwrap()
                .answer
        );
        assert_eq!(json!(answer.answer)["value"], value);
    }
}

#[test]
fn guards_follow_the_axis_and_scale_of_the_observation() {
    for (expr, value) in [
        ("x+0", "3"),
        ("1*x", "3"),
        ("2*x", "6"),
        ("1-2*x", "-5"),
        ("x/2", "3/2"),
    ] {
        let p = format!("Model positive x; x^2=9; find {expr}");
        let mut c = discover(&p, DEFAULT_BUDGET).certificate.unwrap();
        assert!(c.verify());
        assert_eq!(json!(c.answer)["value"], value);
        c.problem = p.replace("positive x", "real x");
        assert!(!c.verify());
    }
    // A projected interval alone cannot exclude a missing point or prove
    // positivity of the residual factor of a cubic.
    for (problem, expected) in [
        ("Model real x; x^2=9; x!=-3; find 2*x+1", "7"),
        ("Model positive x; x^3=8; find 2*x", "4"),
    ] {
        let c = discover(problem, DEFAULT_BUDGET).certificate.unwrap();
        assert_eq!(json!(c.answer)["value"], expected);
        assert!(c.verify());
    }
}

#[test]
fn natural_index_requires_a_bound_and_keeps_every_condition() {
    let problem = "Model natural r,s; r+s=1; find r*s";
    let d = discover(problem, DEFAULT_BUDGET);
    assert!(d.trials.iter().any(|t| t.index.is_some()));
    let mut c = d.certificate.unwrap();
    assert!(c.verify());
    assert_eq!(json!(c.answer)["value"], "0");
    assert!(discover(problem, d.work - 1).certificate.is_none());
    for invalid in [
        "Model natural r,s; r+s=1; r!=0; s!=0; find r*s",
        "Model natural r; real s; r+s=1; find r*s",
        "Model natural r,s; r-s=1; find r*s",
        "Model natural r,s; r+s=2; find r*s",
    ] {
        assert!(
            discover(invalid, DEFAULT_BUDGET).certificate.is_none(),
            "{invalid}"
        );
        c.problem = invalid.into();
        assert!(!c.verify());
    }
    c.problem = problem.into();
    if let Answer::Determined { value, .. } = &mut c.answer {
        *value = "1".into();
    }
    assert!(!c.verify());
}

#[test]
fn a_recovered_model_replays_with_the_original_budget() {
    let d = discover(
        "The product of two numbers is 4 and their sum is 4. Find the square of their sum.",
        DEFAULT_BUDGET,
    );
    let c = d.certificate.unwrap();
    assert_eq!(json!(c.answer)["value"], "16");
    let replay = discover(d.interpretation.as_deref().unwrap(), d.work);
    assert_eq!(replay.certificate.unwrap().answer, c.answer);

    // One fixed coordinate alone does not settle the others.
    let q = "Model real x,y,z; x*y=4; x+y=4; z=2; find (x+y)^2";
    let c = discover(q, 239).certificate.unwrap();
    assert!(c.verify() && c.projection.unwrap().quadratic.is_none());
}

#[test]
fn the_index_never_displaces_an_existing_projection() {
    for (target, budget, value) in [("(x^2+y^2)/2", 132, "1/2"), ("x^2+y^2", 132, "1")] {
        let q = format!("Model natural x,y; x+y=1; x*y=0; find {target}");
        let d = discover(&q, budget);
        assert!(d.trials.iter().all(|trial| trial.index.is_none()));
        let cert = d.certificate.unwrap();
        assert!(cert.projection.is_some() && cert.verify());
        assert_eq!(json!(cert.answer)["value"], value);
    }
}

#[test]
fn ambiguity_stops_at_explicit_operands() {
    for s in ["1,5 and 2,5", "1,25 and 2,50", "1,000 and 2,000"] {
        let d = discover(&format!("Find the sum of {s}."), DEFAULT_BUDGET);
        assert!(d.reason.unwrap().contains("ambiguous number"));
        assert_eq!(d.work, 0);
        assert!(d.interpretation.is_none() && d.certificate.is_none());
    }
    for (q, v) in [
        ("Find the sum of 1.5 and 2.5.", "4"),
        ("Find the sum of [1,5,2,5].", "13"),
        ("Compute sum(1,5)", "6"),
        ("Let A=(2,3). Find the x-coordinate of A.", "2"),
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert_eq!(json!(c.answer)["value"], v);
        assert!(c.verify());
    }
}

#[test]
fn inspect_and_replay_bind_the_same_domain() {
    for (q, v) in [
        ("Theory x:real; x^2=7; find x^4", "49"),
        ("Let x be a real number. If x^2=7, find x^4.", "49"),
        ("Let x be a number. If x^2=7, find x^4.", "49"),
        ("Determine the absolute value of x given x^2=9", "3"),
        ("Find the absolute value of x given x^2=9", "3"),
        ("Theory x,y:natural; x+y=1; find 3*abs(x-y)", "3"),
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        let preview = discover(q, 0);
        assert_eq!(preview.interpretation, d.interpretation);
        assert_eq!(preview.work, 0);
        assert_eq!(preview.reason.as_deref(), Some("budget exhausted"));
        let target = discover(d.interpretation.as_deref().unwrap(), d.work);
        let c = d.certificate.unwrap();
        assert!(c.verify());
        assert_eq!(c.answer, target.certificate.unwrap().answer);
        assert_eq!(json!(c.answer)["value"], v);
        assert!(discover(q, d.work - 1).certificate.is_none());
    }
    let mut c = discover("Theory x:real; x^2=7; find x^4", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    for q in [
        "Theory x:integer; x^2=7; find x^4",
        "Determine x^4 given x^2=7",
    ] {
        c.problem = q.into();
        assert!(!c.verify() && c.lean_source().is_err());
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none());
    }
}

#[test]
fn equivalent_integer_conditions_keep_their_witnesses() {
    for (q, v) in [
        ("Model natural n; 2*n<=11; maximum n", "5"),
        ("Model integer n; n>=0; n<6; maximum n", "5"),
        ("Model natural n; -2*n>=-11; maximum n", "5"),
        ("Model natural n; 2*n>10; minimum n", "6"),
        ("Model natural n; n/3<2; maximum n", "5"),
        ("Model real n; 2*n<=11; maximum n", "11/2"),
        ("Model natural x,y; x+y=1; 0<=2*x; find x*y", "0"),
    ] {
        let c = discover(q, DEFAULT_BUDGET)
            .certificate
            .unwrap_or_else(|| panic!("{q}"));
        assert!(c.verify());
        assert_eq!(json!(c.answer)["value"], v);
    }
    let mut c = discover("Model natural x,y; x+y=1; find abs(x-y)", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    for q in [
        "Model natural x,y; x+y=1; x>0; y>0; find abs(x-y)",
        "Model natural x,y; x+y=1; x!=0; y!=0; find abs(x-y)",
        "Model integer x,y; x+y=1; x>=-1; y>=0; find abs(x-y)",
        "Model natural x,y; x+y=2; find abs(x-y)",
        "Model natural x,y; x+y=1; find 1/x",
        "Model natural x,y; x+y=1; find abs(z-y)",
    ] {
        c.problem = q.into();
        assert!(!c.verify() && c.lean_source().is_err(), "{q}");
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn replay_preserves_inferred_witness_requirements() {
    for q in [
        "The sum of x and y is 7. If x*y=11, find x^4+y^4.",
        "The product of x and y is 11. If x+y=7, find x^4+y^4.",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        let text = d.interpretation.as_deref().unwrap();
        assert_eq!(text.matches("inferred real").count(), 2);
        let replay = discover(text, DEFAULT_BUDGET);
        assert!(d.certificate.is_none() && replay.certificate.is_none());
        assert_eq!(d.reason, replay.reason);
        assert_eq!(discover(q, 0).interpretation, d.interpretation);
        let mut c = discover(&text.replace("inferred real", "real"), DEFAULT_BUDGET)
            .certificate
            .unwrap();
        assert_eq!(json!(c.answer)["value"], "487");
        c.problem = text.into();
        assert!(!c.verify() && c.lean_source().is_err());
    }
}

#[test]
fn composed_witnesses_obey_the_original_restrictions() {
    for (q, v) in [
        ("Model natural x,y; x+y=2; x!=1; find abs(x-y)", "2"),
        ("Model natural x,y; x+y=2; x!=0; find x/x", "1"),
        (
            "Let x be a real number. If x^2=9, find the absolute value of x.",
            "3",
        ),
        ("Theory x:real; x^2=9; find abs(x)", "3"),
        ("Model natural x; x^2=9; find abs(x)", "3"),
        ("Model integer x; x^2=9; x>0; find abs(x)", "3"),
        ("Model natural x,y; x+y=1; x!=0; find abs(x-y)", "1"),
        ("Model integer n; 2*n<=-11; maximum n", "-6"),
        ("Model integer n; 2*n> -11; minimum n", "-5"),
        ("Model real n; 2*n<=-11; maximum n", "-11/2"),
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        let c = d
            .certificate
            .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
        assert_eq!(json!(c.answer)["value"], v);
        assert!(c.verify(), "{q}");
        let preview = discover(q, 0);
        assert_eq!(preview.interpretation, d.interpretation);
        if q.starts_with("Let ") {
            assert_eq!(d.clauses.len(), 3);
            assert_eq!(json!(preview.clauses), json!(d.clauses));
        }
        let replay = discover(d.interpretation.as_deref().unwrap_or(q), d.work);
        assert_eq!(replay.certificate.unwrap().answer, c.answer);
        assert!(discover(q, d.work - 1).certificate.is_none(), "{q}");
    }
    let mut c = discover("Model natural x; x^2=9; find abs(x)", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    assert_eq!(json!(c.answer)["example"]["x"], "3");
    for q in [
        "Model natural x; x^2=9; x!=3; find abs(x)",
        "Model integer x; 4*x^2=9; find abs(x)",
        "Model real x; x^2=9; x>3; find abs(x)",
        "Model natural x,y; x+y=1; x!=0; x!=1; find abs(x-y)",
    ] {
        c.problem = q.into();
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
        assert!(!c.verify() && c.lean_source().is_err(), "{q}");
    }
}

#[test]
fn the_same_restrictions_apply_to_polynomials_and_scalar_targets() {
    for q in [
        "Model natural x,y; x+y=5; x>3; x!=5; find x*y",
        "Theory x,y:natural; x+y=5; x>3; x!=5; find x*y",
        "Model integer x,y; x+y=5; x>3; x!=5; y>=0; find abs(x*y)",
        "Model integer x,y; x+y=5; 2*x>=-1; y>=0; x!=5; x>3; find x",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        let c = d
            .certificate
            .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
        assert_eq!(json!(c.answer)["value"], "4");
        assert!(c.verify());
        let replay = d.interpretation.as_deref().unwrap_or(q);
        assert_eq!(
            discover(replay, d.work).certificate.unwrap().answer,
            c.answer
        );
        assert!(discover(q, d.work - 1).certificate.is_none());
    }
    for q in [
        // Keeping only natural points would lose (-1, 2).
        "Model integer x,y; x+y=1; x>=-1; y>=0; x!=1; find abs(x*y)",
        "Model integer x,y; x+y=1; 2*x> -3; y>=0; x!=1; find x*y",
        "Model natural x,y; x+y=4; x!=2; find (x-y)^2",
        "Model natural x,y; x+y=1; x>0; y>0; find x*y",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn projections_must_establish_the_operand_before_the_scalar_step() {
    for (q, v) in [
        ("Model real z; z^2=576; z>0; find sqrt(z+1)", "5"),
        ("Model real z; z^2=576; z>0; find 1/(z+24)", "1/48"),
        ("Model real r; r^2=26; find (r^2)/(r^2)", "1"),
        ("Model real r; r^2=26; find floor(r^2)", "26"),
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        let c = d.certificate.unwrap();
        assert_eq!(json!(c.answer)["value"], v);
        assert!(c.verify());
        assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
        assert!(discover(q, d.work - 1).certificate.is_none());
        let mut bad = c.clone();
        bad.composition.as_mut().unwrap().steps[0].values[0] = "0".into();
        assert!(!bad.verify() && bad.lean_source().is_err());
        let mut bad = c.clone();
        bad.composition.as_mut().unwrap().steps.clear();
        assert!(!bad.verify());
        let mut bad = c;
        bad.problem = q.replace("z>0; ", "").replace("real r", "inferred real r");
        assert!(!bad.verify() && bad.lean_source().is_err());
    }
    for q in [
        "Model real z; z^2=576; find sqrt(z+1)",
        "Model real z; z^2=576; z<0; find 1/(z+24)",
        "Model real r; r^2=0; find (r^2)/(r^2)",
        "Model integer r; r^2=26; find abs(r^2)",
        "Model inferred real r; r^2=26; find floor(r^2)",
        "Model real t; t^2=sqrt(-625); find abs(t)",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
#[ignore = "requires Lean 4.37.1"]
fn closed_premises_and_the_final_calculation_are_checked_together() {
    for (q, v) in [
        ("Model real t; t^2=choose(5,1)^2; find abs(t)", "5"),
        ("Determine abs(t) given t^2=sqrt(625)", "5"),
        ("Model real r; r^2=sqrt(4); find abs(r^2)", "2"),
        ("Model real z; z^2=16; z>0; find choose(z+1,2)", "10"),
        (
            "Model natural x,y; x+y=choose(3,1); x>1; x!=3; find x*y",
            "2",
        ),
    ] {
        let mut c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert_eq!(json!(c.answer)["value"], v);
        assert!(c.verify() && nietslov::lean::verify_goal(&c).unwrap());
        c.problem = q
            .replace("choose(5,1)", "choose(6,1)")
            .replace("625", "16")
            .replace("sqrt(4)", "sqrt(9)")
            .replace("z>0", "z<0")
            .replace("choose(3,1)", "choose(2,1)");
        assert!(!c.verify() && c.lean_source().is_err());
    }
}

#[test]
fn an_implied_integer_bound_does_not_displace_a_short_proof() {
    let q = "Model integer x,y; x+y=50000; x>0; y>=0; find abs(x+y)";
    let c = discover(q, 57).certificate.unwrap();
    assert_eq!(json!(c.answer)["value"], "50000");
    assert!(c.verify());
}
