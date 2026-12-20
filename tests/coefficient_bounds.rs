use nietslov::goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET};

const Q:&str="Model real a,b,c,d,e,f,g,h; a^2+e^2=1; a*b+b*a+e*f+f*e=0; a*c+c*a+b*b+e*g+g*e+f*f=14; a*d+d*a+b*c+c*b+e*h+h*e+f*g+g*f=0; b*d+d*b+c*c+f*h+h*f+g*g=49; c*d+d*c+g*h+h*g=0; d*d+h*h=36; maximum b^2+f^2";

#[test]
fn attainment_and_a_positive_semidefinite_slack_are_both_required() {
    let result = discover(Q, DEFAULT_BUDGET);
    let c = result.certificate.unwrap();
    assert!(
        matches!(&c.answer,Answer::Extremum{value,identity:Some(BoundIdentity::Hankel),..} if value=="36")
    );
    assert!(c
        .verify_with_resources(Resources::with_work(result.work))
        .is_ok());
    assert!(c.verify_with_resources(Resources::with_work(1)).is_err());
    assert!(discover(Q, 1).certificate.is_none());
    for i in 0..7 {
        let mut changed = c.clone();
        let Answer::Extremum {
            weights,
            example,
            value,
            ..
        } = &mut changed.answer
        else {
            panic!()
        };
        match i {
            0 => weights.clear(),
            1 => weights.push(weights[0].clone()),
            2 => weights[0].0 = 10000,
            3 => *value = "0".into(),
            4 => {
                example.insert("a".into(), "9".into());
            }
            5 => {
                for v in example.values_mut() {
                    *v = (-v.parse::<nietslov::Rational>().unwrap()).to_string();
                }
            }
            _ => {
                // The weighted value is still 36, but the form is indefinite.
                *weights = vec![(0, "36".to_string())];
            }
        }
        assert_eq!(changed.verify(), i == 5);
    }
}

#[test]
fn missing_or_repeated_terms_cannot_stand_in_for_an_antidiagonal() {
    for p in [
        Q.replace("g*e", "e*c"),
        Q.replace("b*c+c*b", "b*c+b*c+b*c"),
        Q.replace("d*a", "b*c"),
        Q.replace("b^2+f^2", "b^2+g^2"),
        Q.replace("maximum", "c>100; maximum"),
        Q.replace("c*d+d*c+g*h+h*g=0; ", ""),
        Q.replace("=14;", "=15;"),
    ] {
        let a = discover(&p, DEFAULT_BUDGET).certificate;
        assert!(
            !matches!(
                a.map(|c| c.answer),
                Some(Answer::Extremum {
                    identity: Some(BoundIdentity::Hankel),
                    ..
                })
            ),
            "{p}"
        );
    }
}
