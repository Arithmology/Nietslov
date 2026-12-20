use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.to_string(),
    }
}

#[test]
fn product_lags_exclude_the_wraparound_pair() {
    let request = |k: i64| {
        Manifest::from_value(
            &json!({"version":1,"goal":{"evaluate":format!("autocorrelation((1,2,-3,4),{k})")}}),
        )
        .unwrap()
    };
    for (lag, expected) in [(0, "30"), (1, "-16"), (2, "5"), (3, "4")] {
        let m = request(lag);
        let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
        assert_eq!(json!(c.proof.answer)["value"], expected);
        assert!(c.verify_against(&m, None).unwrap());
    }
    for k in [-1, 4] {
        assert!(request(k).compile().is_err())
    }
}

#[test]
fn a_laurent_coefficient_is_an_aperiodic_product() {
    let s="For a real coefficient polynomial Q(t)=b₀+b₁t+⋯+b₃t³ with sum of squared coefficients 5, maximize the square of the coefficient of t³ in the Laurent product Q(t)Q(1/t).";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let direct = Manifest::Declared(Box::new(r.inferred.clone().unwrap()))
        .discover(DEFAULT_BUDGET)
        .unwrap();
    assert_eq!(direct.compiled, r.compiled);
    let c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "25/4");
    assert!(c.verify_against(&m, None).unwrap());
    assert!(!c
        .verify_against(&statement(&s.replace("of t³", "of t²")), None)
        .unwrap());
    assert!(m.discover(0).unwrap().certificate().is_none());
    for bad in [
        s.replace("b₃", "b₄"),
        s.replace("Q(1/t)", "Q(t)"),
        s.replace("b₁", "b₂"),
        s.replace("of t³", "of t⁴"),
    ] {
        assert!(
            statement(&bad).discover(0).unwrap().inferred.is_none(),
            "{bad}"
        );
    }
}

#[test]
fn invalid_measurements_stay_uninterpreted() {
    let pair="Two real data vectors S=(a,b) and T=(c,d) have coordinate totals 2 and 2, squared norms 4 and 4 and dot product 0. Concatenate the two entries of 2S-T with the two entries of S+3T. Find the sample variance of these four numbers, using denominator 3.";
    for s in [
        pair.replace("2S-T","2S-U"),pair.replace("2S-T","2S*T"),pair.replace("c,d","c,d,e"),pair.replace("denominator 3","denominator 4"),
        "A real signal (a,b) has aperiodic autocorrelations 2,1 at lags 0,2 respectively. Find the complete set of possible values of a^2.".into(),
        "A real signal (a,b) has aperiodic autocorrelations 2,1 at lags 0 respectively. Determine a.".into(),
        "A 2 by 3 real matrix has columns U=(x,0), V=(y,z). Their squared lengths are 4,5 respectively, and the squared lengths of U-V are 5. Find the determinant of this matrix.".into(),
        "A position sequence is (0,a,b,c,0), with real interior entries. The sum of the three interior positions is 3, their first moment a+2b+4c is 6, and b=1. Find the smallest possible maximum absolute second difference over the three consecutive triples.".into()
    ]{
        let r=statement(&s).discover(DEFAULT_BUDGET).unwrap();
        assert!(r.inferred.is_none()&&r.certificate().is_none(),"{s}");
    }
}
