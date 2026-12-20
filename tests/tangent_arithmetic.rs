use nietslov::{
    goal::{discover, Answer, BoundIdentity, DEFAULT_BUDGET},
    lean,
};

#[test]
#[ignore = "requires Lean"]
fn residuals_can_occur_inside_squares() {
    for s in [
        "Model real a,b,c; a=0; b+c=1; minimum (a+b/3+c/4)^2+(3/7)*(b-2*c)^2+(1/5)*c^2",
        "Model real x,y; maximum -2*(x-3)^2-(y+2)^2",
        "Model real x,y; x>=0; 4*x^2+9*y^2=36; maximum 4*x",
    ] {
        let mut c = discover(s, DEFAULT_BUDGET).certificate.unwrap();
        assert!(c.verify());
        assert!(lean::verify_goal(&c).unwrap());
        let Answer::Extremum {
            identity: Some(BoundIdentity::Tangent),
            value,
            ..
        } = &mut c.answer
        else {
            panic!()
        };
        *value = "1000".into();
        assert!(c.lean_source().is_err());
    }
}
