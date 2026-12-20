use nietslov::goal::{discover, Answer, Resources, DEFAULT_BUDGET};
const Q:&str="Model real x,y; nonnegative u,v; x>=-2; x<=3; y>=-2; y<=3; u+v=1; u*x+v*y=1; maximum u*x^2+v*y^2";
const FOUR:&str="Model real x,y; nonnegative u,v; x>=-3; x<=3; y>=-3; y<=3; u+v=1; u*x+v*y=0; u*x^2+v*y^2=2; u*x^3+v*y^3=0; minimum u*x^4+v*y^4";

#[test]
fn endpoint_and_irrational_witnesses() {
    for (q, v, poly) in [(Q, "7", ["-6", "-1", "1"]), (FOUR, "4", ["-2", "0", "1"])] {
        let r = discover(q, DEFAULT_BUDGET);
        let c = r.certificate.unwrap();
        assert!(matches!(&c.answer,Answer::Quadrature{value,nodes,..} if value==v&&nodes==&poly));
        assert!(c
            .verify_with_resources(Resources::with_work(r.work))
            .is_ok());
        assert!(c.verify_with_resources(Resources::with_work(1)).is_err());
        assert!(discover(q, 1).certificate.is_none());
        for i in 0..4 {
            let mut changed = c.clone();
            if let Answer::Quadrature {
                value,
                nodes,
                numerator,
                slots,
            } = &mut changed.answer
            {
                match i {
                    0 => *value = "0".into(),
                    1 => nodes[0] = "0".into(),
                    2 => numerator.clear(),
                    _ => slots.swap(0, 1),
                }
            }
            assert!(!changed.verify());
        }
    }
}

#[test]
fn common_support_and_all_moments_are_required() {
    for p in [
        FOUR.replace("y<=3", "y<3"),
        FOUR.replace("x>=-3", "x>=-1"),
        FOUR.replace("u*x^3", "v*x^3"),
        FOUR.replace("=2;", "=-1;"),
        FOUR.replace("=2;", "=0;"),
        FOUR.replace("=2;", "=12;"),
        FOUR.replace("=1;", "=2;"),
        FOUR.replace("minimum", "maximum"),
        FOUR.replace("v*y^4", "v*x^4"),
    ] {
        assert!(!matches!(
            discover(&p, DEFAULT_BUDGET).certificate.map(|v| v.answer),
            Some(Answer::Quadrature { .. })
        ));
    }
}
