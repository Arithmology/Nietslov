use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};

fn family(n: usize, d: usize, goal: Value, pair: &str) -> Value {
    json!({"version":1,"given":{"L":format!("1..{n}")},
    "unknowns":{"v":{"type":"vectors","count":n,"dimension":d}},
    "constraints":[{"forall":{"i":"L"},"require":"norm2(v(i))=1"},
    {"forall":{"i":"L","j":"L"},"where":"i<j","require":pair}],
    "goal":goal})
}
fn prove(v: &Value, target: &str) {
    let d = Manifest::from_value(v).unwrap();
    let b = Resources::with_work(2_000_000);
    let r = d.discover_with_resources(b).unwrap();
    let mut c = r.certificate().unwrap();
    let Answer::GramExtremum { value, gram } = &c.proof.answer else {
        panic!()
    };
    assert_eq!(value, target);
    assert_eq!(
        gram.len(),
        v["unknowns"]["v"]["count"].as_u64().unwrap() as usize
    );
    assert!(c
        .verify_against(&d, Some(Resources::with_work(r.result.work)))
        .unwrap());
    for short in [
        Resources::with_work(r.result.work - 1),
        Resources {
            table_bytes: 0,
            ..b
        },
    ] {
        assert!(d
            .discover_with_resources(short)
            .unwrap()
            .certificate()
            .is_none());
        assert!(c.verify_against(&d, Some(short)).is_err());
    }
    if let Answer::GramExtremum { gram, .. } = &mut c.proof.answer {
        gram[0][0] = "0".into();
    }
    assert!(!c.verify_against(&d, Some(b)).unwrap());
}
#[test]
fn same_bound_in_two_pair_coordinates() {
    let target = json!({"maximum":"sum(a in L,b in L where b>a: indicator(dot(v(b),v(a))=0))"});
    let a = family(20, 10, target.clone(), "2<=distance2(v(i),v(j))");
    let b = family(20, 10, target, "dot(v(j),v(i))<=0");
    assert_eq!(
        Manifest::from_value(&a).unwrap().compile(),
        Manifest::from_value(&b).unwrap().compile()
    );
    prove(&a, "180");
    prove(&b, "180");
}
#[test]
fn sharp_energy_and_lines() {
    let a = family(
        12,
        11,
        json!({"minimum":"sum(i in L,j in L where i<j: 1/distance2(v(i),v(j)))"}),
        "distance2(v(i),v(j))>0",
    );
    prove(&a, "121/4");
    let b = family(
        15,
        14,
        json!({"minimum":"max(i in L,j in L where i<j: dot(v(i),v(j))^2)"}),
        "dot(v(i),v(j))^2<1",
    );
    prove(&b, "1/196");
}
#[test]
fn respect_strict_and_incomplete_constraints() {
    let mut a = family(
        20,
        10,
        json!({"maximum":"sum(i in L,j in L where i<j: indicator(dot(v(i),v(j))=0))"}),
        "2<distance2(v(i),v(j))",
    );
    let fails = |x: &Value| {
        Manifest::from_value(x)
            .unwrap()
            .discover(1_000_000)
            .ok()
            .and_then(|r| r.certificate())
            .is_none()
    };
    assert!(fails(&a));
    a["constraints"][1]["require"] = json!("2<=distance2(v(i),v(j))");
    a["constraints"][1]["where"] = json!("i+1<j");
    assert!(fails(&a));
    a["constraints"][1]["where"] = json!("i<j");
    a["constraints"].as_array_mut().unwrap().push(json!("0=1"));
    assert!(fails(&a));
}
