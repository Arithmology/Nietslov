use nietslov::goal::{discover, Answer, Certificate, DEFAULT_BUDGET};

fn check(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q}: {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn cancellation_needs_a_guard_and_a_witness() {
    let mut c = check("Model positive x,y,z,t; x*y=z; x*t=z^2; find t-y*z");
    assert!(matches!(&c.answer,Answer::Determined{value,..} if value=="0"));
    c.problem = c.problem.replace("positive", "real");
    assert!(!c.verify());
    assert!(discover(&c.problem, DEFAULT_BUDGET).certificate.is_none());
    assert!(discover(
        "Model positive x,y,z,t; x*y=z; x*t=z^2; x=0; find t-y*z",
        DEFAULT_BUDGET
    )
    .certificate
    .is_none());
}

#[test]
fn the_image_must_cover_both_signs_and_every_reciprocal_choice() {
    let mut c = check("Image b given a^2+b^2+c^2=101; a*b+b*c=54; a*c=8");
    let Answer::Image { values, examples } = &mut c.answer else {
        panic!()
    };
    assert_eq!(values, &["-9", "-6", "6", "9"]);
    values.pop();
    examples.pop();
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
}

#[test]
fn isolated_cubes_survive_a_change_in_coordinate_order() {
    for vars in ["a,b,c", "c,b,a", "b,a,c"] {
        let q = format!("Model real {vars}; a!=0; a^3+b^2+c=-4; a^3-b^2-c=-12; a*b=4; find a+b+c");
        let c = check(&q);
        assert!(matches!(c.answer,Answer::Determined{value,..} if value=="-4"));
    }
}
