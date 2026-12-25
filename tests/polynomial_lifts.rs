use nietslov::goal::{discover, Answer, DEFAULT_BUDGET};

#[test]
fn no_term_can_disappear_during_replay() {
    let p = "Model natural x,y; x*(x-3)=0; y=x^2+x; maximum y";
    let mut c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    let Answer::Extremum { example, value, .. } = &mut c.answer else {
        panic!()
    };
    assert_eq!(value, "12");
    for x in example.values_mut() {
        *x = "0".into()
    }
    *value = "0".into();
    assert!(!c.verify());
}
#[test]
fn a_second_target_term_cannot_be_dropped() {
    // At x=6, y=2 solves y²+y=x. A lift using just one of the
    // terms previously lost this root and certified zero.
    let p = "Model natural x,y; x*(x-6)=0; y^2+y=x; maximum x";
    let mut c = discover(
        "Model natural x,y; x*(x-6)=0; y=x; maximum x",
        DEFAULT_BUDGET,
    )
    .certificate
    .unwrap();
    c.problem = p.into();
    let Answer::Extremum { example, value, .. } = &mut c.answer else {
        panic!()
    };
    for x in example.values_mut() {
        *x = "0".into()
    }
    *value = "0".into();
    assert!(!c.verify());
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer, Answer::Extremum { value, .. } if value == "6"));
    assert!(c.verify());
}
