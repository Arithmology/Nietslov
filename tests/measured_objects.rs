use nietslov::{
    api, execute,
    goal::{discover, DEFAULT_BUDGET, MEASURE_TYPES, MEASURE_UNITS, OBJECT_TYPES},
    lean,
};
use serde_json::json;

#[test]
fn the_public_contract_preserves_the_quantity_and_the_request() {
    let spec = api::specification("construct").unwrap();
    assert_eq!(spec["objects"], json!(OBJECT_TYPES));
    assert_eq!(spec["dimensions"], json!(MEASURE_TYPES));
    assert_eq!(spec["units"], json!(MEASURE_UNITS));
    let q = "A square has an area of 900 cm². Find its side in m.";
    let d = discover(q, DEFAULT_BUDGET);
    let r = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(r["unit"], "m");
    assert_eq!(r["answer"]["value"], "3/10");
    let spans: Vec<_> = d.clauses.iter().map(|c| &q[c.start..c.end]).collect();
    assert_eq!(
        spans,
        ["A square", "an area of 900 cm²", "Find its side in m"]
    );
    let mut c = d.certificate.unwrap();
    assert!(c.verify());
    assert_eq!(json!(c), r["certificate"]);
    assert_eq!(c.problem, q);
    assert_eq!(
        discover(d.interpretation.as_ref().unwrap(), DEFAULT_BUDGET)
            .certificate
            .unwrap()
            .answer,
        c.answer
    );
    c.problem = c.problem.replace("in m.", "in mm.");
    assert!(!c.verify());
}

#[test]
fn a_common_basis_is_independent_of_order() {
    for h in 1..=5 {
        for km in 1..=8 {
            let a = format!(
                "Measure T:Motion; T={km} km; T={} min; find T in m/h",
                60 * h
            );
            let b = format!(
                "Measure T:Motion; T.time={h} h; T.distance={} m; find T.speed in m/h",
                1000 * km
            );
            let left = discover(&a, DEFAULT_BUDGET);
            let right = discover(&b, DEFAULT_BUDGET);
            assert_eq!(left.unit.as_deref(), Some("m/h"));
            let c = left.certificate.unwrap();
            assert!(c.verify());
            assert_eq!(c.answer, right.certificate.unwrap().answer);
        }
    }
}

#[test]
fn unlicensed_readings_and_hidden_obligations_stay_open() {
    for q in [
        "Measure C:Circle; C=9 m^2; find C.radius in m",
        "A circle has an area of 9 square meters. Find its radius in meters.",
        "Measure M:Motion; M=2; M=3 s; find M in m/s",
        "Measure R:Rectangle; R=3 cm; R=4 cm; find R.area in cm^2",
        "Measure S:Square; S.side=2 m; S.area=9 m^2; find S.side in cm",
        "Measure T:RightTriangle; T.a=1 m; T.b=1 m; find T.area in m^2",
        "Measure T:Triangle; T.base=2 m; T.height=3 min; find T.area in m^2",
        "A square has an area of 9 m^2. Find its side in m if it is even.",
        "Model positive x; (x-1)*(x^2-2)=0; find x",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn imports_respect_local_meaning() {
    let q = "Theory type Flow(x:real); f:Flow; f.x=7; find f.x";
    assert_eq!(
        json!(discover(q, DEFAULT_BUDGET).certificate.unwrap().answer)["value"],
        "7"
    );
}

#[test]
fn the_guard_and_every_coefficient_are_checked() {
    let q = "Model nonnegative x; x^4=16; find x";
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert_eq!(
        c.projection.as_ref().unwrap().positive_factor,
        ["4", "0", "1"]
    );
    for fake in [
        vec![],
        vec!["4", "-1", "1"],
        vec!["3", "0", "1"],
        vec!["4", "0", "2"],
        vec!["0", "0", "1"],
        vec!["1/0", "0", "1"],
    ] {
        let mut bad = c.clone();
        bad.projection.as_mut().unwrap().positive_factor =
            fake.into_iter().map(String::from).collect();
        assert!(!bad.verify());
    }
    let mut unguarded = c;
    unguarded.problem = q.replace("nonnegative", "real");
    assert!(!unguarded.verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_the_normalized_equations_and_positive_factor() {
    let q = "A cube has volume 8 L. Calculate its side in cm.";
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert_eq!(json!(c.answer)["value"], "20");
    assert!(lean::verify_goal(&c).unwrap());
}

#[test]
fn measured_interpretations_retain_the_basis() {
    for (q,unit) in [
        ("A cube has volume 8 cm³. Calculate its side in cm.", "cm"),
        ("A cube has volume 8 m³. Calculate its side in m.", "m"),
        ("Measure T:Motion; T=8 km; T=4 h; find T.speed", "km/h"),
        ("Measure A:Motion; B:Motion; A=3 km; A=20 min; B.speed=A.speed; B=12 km; find B.time in h","h"),
    ] {
        let d = discover(q,DEFAULT_BUDGET);
        let text = d.interpretation.as_deref().unwrap();
        let clauses = d.clauses.iter().flat_map(|c|c.statements.iter().cloned()).collect::<Vec<_>>();
        assert_eq!(text, format!("Measure {}", clauses.join("; ")));
        let replay = discover(text,d.work);
        assert_eq!(d.unit.as_deref(),Some(unit));
        assert_eq!(d.unit,replay.unit);
        assert_eq!(d.unit,discover(q,0).unit);
        assert_eq!(replay.interpretation,d.interpretation);
        assert_eq!(d.certificate.unwrap().answer,replay.certificate.unwrap().answer);
    }
    for (field, reason) in [
        ("x in s", "missing or incompatible units"),
        ("missing", "missing or ambiguous measurement role"),
    ] {
        let q = format!("Measure T:Point; T.x=8 m; T.y=6 m; find T.{field}");
        let d = discover(&q, DEFAULT_BUDGET);
        assert_eq!(d.reason.as_deref(), Some(reason));
        assert!(d.certificate.is_none());
    }
}
