use nietslov::goal::{discover, Answer, Resources, DEFAULT_BUDGET};

#[test]
fn the_actual_triples_determine_the_components() {
    let p = "Space v0,v1,v2,v3,v4,v5,v6,v7,v8,v9,v10,v11,v12,v13,v14 in 0..1; where \
        v0+v1+v2<=2 & v3+v4+v5<=2 & v6+v7+v8<=2 & v9+v10+v11<=2 & v12+v13+v14<=2; \
        maximum v0+v1+v2+v3+v4+v5+v6+v7+v8+v9+v10+v11+v12+v13+v14";
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Value{value} if value=="10"));
    assert!(c.verify());
    let mut tiny = Resources::with_work(DEFAULT_BUDGET);
    tiny.table_bytes = 1;
    assert!(c.verify_with_resources(tiny).is_err());
    let row = "v0+v1+v2<=2";
    for (q, x) in [
        (p.replace("v0+v1+v2<=2 & ", ""), "11"),
        (p.replace(row, "v0+v1+v3<=2"), "11"),
        (p.replace(row, "v0+v1+v2<=1"), "9"),
        (p.replace(row, "v2+v1+v0<3 & 2>=v0+v1+v2"), "10"),
    ] {
        let d = discover(&q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(matches!(&d.answer,Answer::Value{value} if value==x));
        let mut changed = c.clone();
        changed.problem = q;
        assert_eq!(changed.verify(), x == "10");
    }
}

#[test]
fn a_unique_line_per_pair_need_not_give_ternary_coordinates() {
    // The Fano plane has seven points and maximum four. Each disjoint
    // triple contributes another two.
    let p = "Space v0,v1,v2,v3,v4,v5,v6,v7,v8,v9,v10,v11,v12,v13,v14,v15 in 0..1; where \
        v0+v1+v3<=2 & v1+v2+v4<=2 & v2+v3+v5<=2 & v3+v4+v6<=2 & v4+v5+v0<=2 & \
        v5+v6+v1<=2 & v6+v0+v2<=2 & v7+v8+v9<=2 & v10+v11+v12<=2 & v13+v14+v15<=2; \
        maximum v0+v1+v2+v3+v4+v5+v6+v7+v8+v9+v10+v11+v12+v13+v14+v15";
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Value{value} if value=="10"));
    assert!(c.verify());
}
