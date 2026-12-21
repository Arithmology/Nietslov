use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};

fn input(v: Value) -> Manifest {
    Manifest::from_value(&json!({"version":1,"goal":{"integral":v}})).unwrap()
}
fn exact(v: Value, answer: &str) {
    let m = input(v);
    let r = m.discover(10000000).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(
        c.proof.answer,
        Answer::Value {
            value: answer.into()
        }
    );
    let budget = Resources::with_work(r.result.work);
    assert!(c.verify_against(&m, Some(budget)).unwrap());
    let short = Resources::with_work(budget.work - 1);
    assert!(m
        .discover_with_resources(short)
        .unwrap()
        .certificate()
        .is_none());
    assert!(c.verify_against(&m, Some(short)).is_err());
    c.proof.answer = Answer::Value {
        value: "-999".into(),
    };
    assert!(!c.verify_against(&m, Some(budget)).unwrap());
}

#[test]
fn scalar_moments_and_exact_replay() {
    let d = json!({"hermitian_gaussian":{"order":1,"diagonal_variance":1,"off_diagonal_component_variance":"1/2"}});
    // E[Z^34] = 33!! for a real standard normal.
    let v = (1..34)
        .step_by(2)
        .map(|k| k as u128)
        .product::<u128>()
        .to_string();
    for f in ["H^34", "H^17*H^17"] {
        exact(json!({"domain":d,"expectation":[{"trace":f}]}), &v);
    }
    exact(
        json!({"domain":d,"covariance":[{"trace":"H^2"},{"trace":"H^4"}]}),
        "12",
    );
    exact(
        json!({"domain":d,"expectation":[{"abs_det":"H/2","power":4}]}),
        "3/16",
    );
    let unitary = json!({"haar":{"unitary":3}});
    exact(
        json!({"domain":unitary,"expectation":[{"abs_det":"2*I-U","power":2}]}),
        "85",
    );
    let s = json!({"haar":{"unitary_symplectic":2}});
    exact(
        json!({"domain":s,"expectation":[{"trace":"U","power":4}]}),
        "2",
    );
    exact(
        json!({"domain":s,"expectation":[{"abs_det":"I-U","power":2}]}),
        "5",
    );
}

#[test]
fn positive_weights_and_unions() {
    let unit = json!({"interval":[0,1]});
    for (beta, v) in [(0, "1/4"), (2, "1/16"), (4, "1/64")] {
        exact(
            json!({"domain":{"product":[unit,unit],"density":{"each":[],"pair_difference_power":beta}},"probability":{"each_in":[[0,"1/4"],["1/8","1/2"]]}}),
            v,
        );
    }
    let invalid = json!({"domain":{"product":[unit],"density":{"each":[{"linear":[1,-2],"power":1}],"pair_difference_power":2}},"probability":{"each_in":[[0,1]]}});
    assert!(input(invalid).compile().is_err());
}
#[test]
fn wall_and_collision_events() {
    let m = json!({"walks":{"start":[1,3],"end":[1,3],"increments":[-1,1],"steps":2}});
    for (constraints, v) in [
        (json!([]), "1"),
        (json!(["positive"]), "1/2"),
        (json!(["strictly_increasing"]), "3/4"),
        (json!(["positive", "strictly_increasing"]), "1/4"),
    ] {
        exact(
            json!({"domain":m,"probability":{"every_time":constraints}}),
            v,
        );
    }
    for points in [[1, 2], [2, 1]] {
        let mut bad = m.clone();
        bad["walks"]["start"] = json!(points);
        assert!(
            input(json!({"domain":bad,"probability":{"every_time":["strictly_increasing"]}}))
                .compile()
                .is_err()
        );
    }
}
#[test]
fn unsupported_conditions_stop() {
    let q = json!({"domain":{"haar":{"unitary":2}},"expectation":[{"trace":"U"}]});
    let mut extra = q.clone();
    extra["conditions"] = json!(["unrecognized"]);
    assert!(Manifest::from_value(&json!({"version":1,"goal":{"integral":extra}})).is_err());
    let mut bad = q.clone();
    bad["expectation"][0] = json!({"abs_det":"U-I","power":3});
    assert!(input(bad).compile().is_err());
    let mut too_large = q.clone();
    too_large["expectation"][0] = json!({"trace":"U^999999"});
    assert!(input(too_large).compile().is_err());
    let mut many = q.clone();
    many["expectation"][0] = json!({"trace":"U","power":200});
    let d = input(many);
    let r = d
        .discover_with_resources(Resources {
            table_bytes: 1,
            ..Default::default()
        })
        .unwrap()
        .result;
    assert_eq!(r.reason.as_deref(), Some("table budget exhausted"));
    assert!(r.certificate.is_none());
}
