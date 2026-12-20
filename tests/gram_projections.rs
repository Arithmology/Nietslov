use nietslov::goal::{discover, Answer, Resources, DEFAULT_BUDGET};

const FRAME:&str="Model real a,b,c,d; a^2+b^2=1; c^2+d^2=1; minimum (a*a+b*b)^2+(a*c+b*d)^2+(d*b+c*a)^2+(c*c+d*d)^2";
const EDGE: &str =
    "Model real a,b,c,d,e,f; a^2+b^2=1; c^2+d^2=1; e^2+f^2=1; maximum (a*e+b*f-c*e-d*f)^2";
const PAIRS:&str="Model real a,b,c,d; (a-b)^2<=2; (c-a)^2<=2; (a-d)^2<=2; (b-c)^2<=2; (b-d)^2<=2; (c-d)^2<=2; maximum (a-b)^2+(a-c)^2+(d-a)^2+(b-c)^2+(b-d)^2+(c-d)^2";

#[test]
fn bind_objective_rank_and_work() {
    for (p, value) in [(FRAME, "2"), (EDGE, "4"), (PAIRS, "8")] {
        let d = discover(p, DEFAULT_BUDGET);
        let mut c = d.certificate.unwrap();
        assert_eq!(c.problem, p);
        assert!(c
            .verify_with_resources(Resources::with_work(d.work))
            .is_ok());
        assert!(c.verify_with_resources(Resources::with_work(1)).is_err());
        assert!(discover(p, 1).certificate.is_none());
        let Answer::GramExtremum { gram, value: v } = &mut c.answer else {
            panic!()
        };
        assert_eq!(v, value);
        gram[0][1] = "sqrt(2)".into();
        assert!(!c.verify());
    }
}

#[test]
fn inconsistent_or_incomplete_systems_do_not_prove_a_projection() {
    for p in [
        FRAME.replace("d*b+c*a", "d*a+c*b"),
        FRAME.replace("d*b+c*a", "d*d+c*c"),
        FRAME.replace("c^2+d^2=1", "c^2+d^2=2"),
        EDGE.replace("-d*f", "+d*f"),
        EDGE.replace("d*f", "d*e"),
        EDGE.replace("maximum", "a>0; maximum"),
        PAIRS.replace("(c-d)^2<=2", "(a-d)^2<=2"),
        PAIRS.replace("(d-a)^2", "(b-a)^2"),
        PAIRS.replace("<=2; maximum", "<2; maximum"),
    ] {
        let d = discover(&p, DEFAULT_BUDGET);
        assert!(
            !matches!(
                d.certificate.map(|c| c.answer),
                Some(Answer::GramExtremum { .. })
            ),
            "{p}"
        );
    }
}
