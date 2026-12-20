use nietslov::goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET};

const SUM: &str = "Model real a,b,c,d; a+b+c+d=0; a^2+b^2+c^2+d^2=12; maximum (a^3+b^3+c^3+d^3)^2";
const FORM: &str = "Model real u,v; minimum 12+u^6+v^6-u^4*v^2-v^4*u^2-u^4-v^4-u^2-v^2+6*u^2*v^2";

#[test]
fn sharp_values_and_exact_identity_replay() {
    for (q, id, v) in [
        (SUM, BoundIdentity::CenteredTrace, "576"),
        (FORM, BoundIdentity::CubicSupport, "11"),
    ] {
        let r = discover(q, DEFAULT_BUDGET);
        let mut c = r.certificate.unwrap();
        assert!(
            matches!(&c.answer,Answer::Extremum{identity:Some(k),value,..} if *k==id&&value==v)
        );
        assert!(c
            .verify_with_resources(Resources::with_work(r.work))
            .is_ok());
        assert!(c.verify_with_resources(Resources::with_work(1)).is_err());
        assert!(discover(q, 1).certificate.is_none());
        if let Answer::Extremum { example, .. } = &mut c.answer {
            *example.values_mut().next().unwrap() = "4".into()
        }
        assert!(!c.verify());
    }
}

#[test]
fn changing_an_orbit_invalidates_the_bound() {
    for (q, broken) in [
        (SUM, SUM.replace("c^3", "b^3")),
        (SUM, SUM.replace("=0", "=1")),
        (SUM, SUM.replace("=12", "=18")),
        (FORM, FORM.replace("-v^4*u^2", "-u^4*v^2")),
        (FORM, FORM.replace("+6*", "+2*")),
        (FORM, FORM.replace("u^6", "u^5")),
        (FORM, FORM.replace("minimum", "u>3; minimum")),
    ] {
        let mut c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        c.problem = broken;
        assert!(!c.verify());
    }
}
