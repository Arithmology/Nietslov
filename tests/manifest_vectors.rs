use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::{json, Value};

fn family(goal: Value) -> Value {
    json!({"version":1,"given":{"I":"1..3"},
        "unknowns":{"X":{"type":"vectors","count":3,"dimension":2}},
        "constraints":[{"forall":{"a":"I"},"require":"norm2(X(a))=1"}],"goal":goal})
}

#[test]
fn scoped_pairs_respect_order_and_extremum_direction() {
    let mut m = family(json!({"maximum":"min(a in I, b in I where a<b: distance2(X(a),X(b)))"}));
    m["constraints"]
        .as_array_mut()
        .unwrap()
        .push(json!({"forall":{"a":"I","b":"I"},"where":"a<b","require":"distance2(X(a),X(b))>0"}));
    let r = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    assert_eq!(r["answer"]["value"], "3");
    let problem = r["compiled"].as_str().unwrap();
    assert_eq!(problem.matches("<=").count(), 3);
    assert_eq!(problem.matches(">0").count(), 1);
    let mut changed = m.clone();
    changed["unknowns"]["X"]["dimension"] = json!(3);
    let c = &r["certificate"];
    assert_eq!(
        execute(&json!({"operation":"verify","manifest":changed,"certificate":c})).unwrap()
            ["valid"],
        false
    );
    let mut wrong = c.clone();
    wrong["proof"]["answer"]["value"] = json!("9");
    assert_eq!(
        execute(&json!({"operation":"verify","manifest":m,"certificate":wrong})).unwrap()["valid"],
        false
    );
    let p = Manifest::from_value(&m).unwrap();
    assert!(p.discover(0).unwrap().certificate().is_none());
    assert!(p
        .discover(DEFAULT_BUDGET)
        .unwrap()
        .certificate()
        .unwrap()
        .verify_against(&p, None)
        .unwrap());

    m["goal"] = json!({"minimum":"max(a in I, b in I where a<b: distance2(X(a),X(b)))"});
    let model = Manifest::from_value(&m).unwrap().compile().unwrap();
    assert_eq!(model.matches(">=").count(), 3);
    assert_eq!(model.matches(">0").count(), 3);
}

#[test]
fn filters_bind_only_inside_an_aggregate() {
    let mut m = family(json!({"maximum":"gram_det(X)"}));
    m["constraints"] = json!(["sum(a in I,b in I where a<b: dot(X(a),X(b)))=0"]);
    let model = Manifest::from_value(&m).unwrap().compile().unwrap();
    assert_eq!(model.split("=0").next().unwrap().matches('*').count(), 6);
    let p = Manifest::from_value(
        &json!({"version":1,"goal":{"evaluate":"sum(a in 1..4,b in 1..4 where a<b & b<=3: a*b)"}}),
    )
    .unwrap();
    let answer = p.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert_eq!(json!(answer.proof.answer)["value"], "11");
    for e in [
        "dot(X(1),X(4))",
        "norm2(X)",
        "dot(X(1),X(3),X(2))",
        "sum(a in I,a in I: norm2(X(a)))",
        "sum(b in I where b<0: 1)",
        "sum(a in I: a)+a",
    ] {
        let m = family(json!({"maximum":e}));
        assert!(Manifest::from_value(&m).unwrap().compile().is_err(), "{e}");
    }
    for n in [0, 4, 5000] {
        let mut m = family(json!({"maximum":"simplex_volume2(X)"}));
        m["unknowns"]["X"]["count"] = json!(n);
        assert!(Manifest::from_value(&m).unwrap().compile().is_err());
    }
    let mut m = family(json!({"minimum":"dot(X(1),Y(1))"}));
    m["unknowns"]["Y"] = json!({"type":"vectors","count":1,"dimension":3});
    assert!(Manifest::from_value(&m).unwrap().compile().is_err());
}

#[test]
fn unsupported_qualifiers_never_disappear() {
    for s in [
        "Four distinct points in the plane may coincide. Find the greatest sum of squared distances over the 6 unordered pairs.",
        "Five points on the unit sphere in 4 dimensions. Find the smallest sum of squared distances over the 9 unordered pairs.",
        "Five points on the unit sphere in 4 dimensions. Find the smallest sum of squared distances over all ordered pairs excluding the diagonal.",
        "Four unit vectors u₁ through u₃ in 2 dimensions. Minimize the sum of squared inner products over all ordered pairs, including the diagonal.",
        "Let a,b,c,d be unit vectors in 2 dimensions. Maximize the square of (a+b)·c+(a-b)·e.",
        "Let a,b,c,d be unit vectors in 2 dimensions. Maximize the square of (a+b)·c+(a-b)·d with a=b.",
        "4 points on the unit sphere in 2 dimensions. Find the greatest squared 2-dimensional volume of their convex hull."
    ]{
        let m=Manifest::Statement{version:1,statement:s.into()};
        assert_eq!(m.compile().unwrap(),s);
    }
}
