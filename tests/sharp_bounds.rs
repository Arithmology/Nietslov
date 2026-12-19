use nietslov::{
    api,
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean,
};

#[test]
fn certificates_bind_the_objective_and_attaining_assignment() {
    let spec = api::specification("construct").unwrap();
    for key in [
        "polar_example",
        "separation_example",
        "sum_of_squares_example",
    ] {
        let q = spec[key]["problem"].as_str().unwrap();
        let d = discover(q, DEFAULT_BUDGET);
        let c = d.certificate.unwrap();
        assert!(c.verify());
        assert!(discover(q, d.work - 1).certificate.is_none());
        let mut bad = c.clone();
        let Answer::Extremum { example, .. } = &mut bad.answer else {
            panic!()
        };
        *example.values_mut().next().unwrap() = "123".into();
        assert!(!bad.verify());
        let mut bad = c;
        let Answer::Extremum { value, .. } = &mut bad.answer else {
            panic!()
        };
        *value = "7".into();
        assert!(!bad.verify());
    }
}

#[test]
fn directions_and_signs_are_not_interchangeable() {
    for h in 2..6 {
        let q =
            format!("Model real a,b,c,d; a^2+b^2=1; c^2+d^2=1; a*c+b*d=0; maximum {h}*a+b+c+7*d");
        let c = discover(&q, DEFAULT_BUDGET).certificate.unwrap();
        let Answer::Extremum { value, .. } = &c.answer else {
            panic!()
        };
        assert_eq!(*value, (h + 7).to_string());
        assert!(c.verify());
        let mut wrong = c;
        wrong.problem = q.replace("a*c+b*d=0", "a*c+b*c=0");
        assert!(!wrong.verify());
    }
    for q in [
        "Model real x,y; x^2+y^2=1; x<1; maximum x^3*y",
        "Model real a,b,c,d; a^2+b^2+a*c=1; c^2+d^2=1; b*d=0; maximum 4*a+b+c+7*d",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none());
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn translated_and_scaled_extrema_verify() {
    for q in ["Model real u,v,w; u^2+v^2+w^2=2; minimum 3*(u^2-v^2)^2+4*(w*u+w*v)^2",
        "Model real a,b,c,d; a+b+c+d=8; a^2+b^2+c^2+d^2=19; maximum ((a-d)*(a-b)*(a-c)*(b-c)*(d-b)*(d-c))^2"] {
        let c=discover(q,DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}
