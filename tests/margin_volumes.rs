use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::{json, Value};

fn section(h: usize, w: usize, r: usize, c: usize) -> Value {
    json!({"version":1,"given":{"I":format!("1..{h}"),"J":format!("1..{w}")},
        "unknowns":{"b":{"type":"matrix","rows":h,"columns":w,"domain":"nonnegative"}},
        "constraints":[{"forall":{"i":"I"},"require":format!("sum(j in J: b(i,j))={r}")},
        {"forall":{"j":"J"},"require":format!("{c}=sum(i in I: b(i,j))")}],
        "goal":{"volume":"normalized_lattice"}})
}
#[test]
fn scaled_and_transposed_sections() {
    for (h, w, r, c, v) in [
        (2, 3, 3, 2, 6),
        (3, 2, 2, 3, 6),
        (2, 3, 6, 4, 24),
        (3, 3, 2, 2, 48),
    ] {
        let m = Manifest::from_value(&section(h, w, r, c)).unwrap();
        let d = m.discover(20_000_000).unwrap();
        let cert = d.certificate().unwrap();
        assert!(matches!(&cert.proof.answer,Answer::Value{value}if value==&v.to_string()));
        assert!(cert
            .verify_against(&m, Some(Resources::with_work(d.result.work)))
            .unwrap());
        let mut short = Resources::with_work(d.result.work - 1);
        assert!(m
            .discover_with_resources(short)
            .unwrap()
            .certificate()
            .is_none());
        assert!(cert.verify_against(&m, Some(short)).is_err());
        short = Resources::with_work(d.result.work);
        short.table_bytes = 1;
        assert!(m
            .discover_with_resources(short)
            .unwrap()
            .certificate()
            .is_none());
    }
}
#[test]
fn inequality_missing_coordinate_and_wrong_margin_fail_closed() {
    let source = section(3, 3, 1, 1);
    let mut data = source.clone();
    for s in [
        "sum(j in J: b(i,j))>=1",
        "b(i,1)+b(i,2)=1",
        "sum(j in J: b(i,j)^2)=1",
        "sum(j in J: b(i,j))=2",
    ] {
        data["constraints"][0]["require"] = json!(s);
        assert!(Manifest::from_value(&data).unwrap().compile().is_err());
    }
    let mut signed = source.clone();
    signed["unknowns"]["b"]["domain"] = json!("real");
    assert!(Manifest::from_value(&signed).unwrap().compile().is_err());
    let mut unused = source;
    unused["unknowns"]["extra"] = json!("nonnegative");
    assert!(Manifest::from_value(&unused).unwrap().compile().is_err());
}
