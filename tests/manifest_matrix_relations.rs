use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

#[test]
fn minor_conditions_include_every_row_and_column_choice() {
    let m = |k| {
        Manifest::from_value(&json!({"version":1,"unknowns":{"u":"real","v":"real"},"given":{"W":{"entries":[[1,2,"u"],[2,"v",12],[1,2,"u"]]}},"constraints":[format!("minors_zero(W,{k})")],"goal":{"find":"u+v"}})).unwrap()
    };
    // The first and last rows coincide. The same 2 by 2 matrix can occur
    // twice across choices, so count distinct constraints after projection.
    assert_eq!(m(2).compile().unwrap().matches("det(").count(), 9);
    for k in [0, 4, -1] {
        assert!(m(k).compile().is_err())
    }
    let problem=Manifest::from_value(&json!({"version":1,"unknowns":{"u":"real","v":"real"},"given":{"W":{"entries":[[1,2,"u"],[2,"v",12]]}},"constraints":["minors_zero(W,2)"],"goal":{"find":"u+v"}})).unwrap();
    let r = problem.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "10");
    assert!(c.verify_against(&problem, None).unwrap());
    assert!(problem.discover(0).unwrap().certificate().is_none());
    c.manifest = m(1);
    assert!(!c.verify_against(&c.manifest, None).unwrap());
}

#[test]
fn matrix_words_keep_order_and_exclusions() {
    let p=Manifest::from_value(&json!({"version":1,"given":{"D":{"entries":[[1,3],[0,1]]}},"unknowns":{"M":{"type":"matrix","rows":2,"columns":2,"domain":"real","symmetric":false}},"constraints":["M(2,1)!=0","det(M)=1","matrix_equal(D*M*D,M*D*M)"],"goal":{"find":"trace(D^4*M)"}})).unwrap();
    let r = p.discover(DEFAULT_BUDGET).unwrap();
    assert!(r.compiled.contains("!=0"));
    let c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "-2");
    assert!(c.verify_against(&p, None).unwrap());
    let mut v = json!(p);
    v["constraints"][2] = json!("matrix_equal(D*D*M,M*D*M)");
    assert!(!c
        .verify_against(&Manifest::from_value(&v).unwrap(), None)
        .unwrap());
    v["constraints"][2] = json!("matrix_equal(D,M) extra");
    assert!(Manifest::from_value(&v).unwrap().compile().is_err());
    v["constraints"][2] = json!("matrix_equal(D,M)");
    v["unknowns"]["M"]["columns"] = json!(3);
    assert!(Manifest::from_value(&v).unwrap().compile().is_err());
}

#[test]
fn an_image_must_retain_both_signs() {
    let m=Manifest::from_value(&json!({"version":1,"given":{"J":{"entries":[[4,0],[0,-4]]}},"unknowns":{"X":{"type":"matrix","rows":2,"columns":2,"domain":"real","symmetric":false},"Y":{"type":"matrix","rows":2,"columns":2,"domain":"real","symmetric":false}},"constraints":["trace(X)=0","trace(Y)=0","det(X)=-1","det(Y)=0","trace(J*X)=0","trace(J*Y)=0","trace(X*Y)=5"],"goal":{"image":"trace(J*X*Y)"}})).unwrap();
    let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["values"], json!(["-20", "20"]));
    assert!(c.verify_against(&m, None).unwrap());
}
