use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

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
