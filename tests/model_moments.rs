use nietslov::{
    goal::{self, DEFAULT_BUDGET},
    manifest::Manifest,
};
use serde_json::json;
fn model(conditions: &str, target: &str) -> String {
    format!("Model real a,b,c,d; {conditions}; find {target}")
}
const FACTS: &str = "a+b+c+d=6; a^2+b^2+c^2+d^2=14; a^3+b^3+c^3+d^3=36; a^4+b^4+c^4+d^4=98";
const SUM: &str = "1/(a+3)^2+1/(b+3)^2+1/(c+3)^2+1/(d+3)^2";
#[test]
fn direct_model_and_manifest_preserve_denominators() {
    let s="Four real numbers a,b,c,d have sums of first, second, third and fourth powers equal to 6, 14, 36 and 98 respectively. Find the sum of 1/(t+3)^2 over the four entries t, counting multiplicity.";
    let m = Manifest::Statement {
        version: 1,
        statement: s.into(),
    };
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(json!(c.proof)["composition"]["plan"], "moments");
    assert!(m
        .discover(r.result.work - 1)
        .unwrap()
        .certificate()
        .is_none());
    assert_eq!(
        json!(
            goal::discover(&model(FACTS, SUM), DEFAULT_BUDGET)
                .certificate
                .unwrap()
                .answer
        ),
        json!(c.proof.answer)
    );
    c.proof.problem = c.proof.problem.replace("+3", "+0");
    assert!(!c.proof.verify());
}
#[test]
fn poles_restrictions_and_missing_moments_are_retained() {
    for text in [
        model(FACTS, &SUM.replace("+3", "+0")),
        model(&format!("{FACTS}; a>10"), SUM),
        model(FACTS, &SUM.replace("a+3", "a+4")),
        model(FACTS.split_once("; a^4").unwrap().0, SUM),
        model(FACTS, SUM).replace("real", "positive"),
    ] {
        assert!(
            goal::discover(&text, DEFAULT_BUDGET).certificate.is_none(),
            "{text}"
        );
    }
}
