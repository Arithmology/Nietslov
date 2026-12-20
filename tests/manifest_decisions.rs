use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
#[test]
fn optimization_requires_the_requested_witness_even_with_ties() {
    for (goal, value) in [("minimizer", "5"), ("maximizer", "29")] {
        let m=Manifest::from_value(&json!({"version":1,"unknowns":{"x":"-2..3","y":"0..5"},"constraints":["x+y=3"],"goal":{(goal):"x^2+y^2"}})).unwrap();
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        let mut c = d.certificate().unwrap();
        assert!(c.verify_against(&m, None).unwrap());
        let nietslov::goal::Answer::Extremum {
            value: v, example, ..
        } = &mut c.proof.answer
        else {
            panic!("missing optimizer")
        };
        assert_eq!(v, value);
        let x = example["x"].parse::<i32>().unwrap();
        let y = example["y"].parse::<i32>().unwrap();
        assert_eq!(x + y, 3);
        assert_eq!((x * x + y * y).to_string(), value);
        example.remove("x");
        assert!(!c.verify_against(&m, None).unwrap());
        assert!(m
            .discover(d.result.work - 1)
            .unwrap()
            .certificate()
            .is_none());
    }
}

#[test]
fn a_pair_of_disjoint_cycles_is_not_a_tour() {
    let m=Manifest::from_value(&json!({"version":1,"unknowns":{"e0t1":"0..1","e0t2":"0..1","e0t3":"0..1","e1t0":"0..1","e1t2":"0..1","e1t3":"0..1","e2t0":"0..1","e2t1":"0..1","e2t3":"0..1","e3t0":"0..1","e3t1":"0..1","e3t2":"0..1"},"constraints":["e0t1+e0t2+e0t3=1","e1t0+e2t0+e3t0=1","e1t0+e1t2+e1t3=1","e0t1+e2t1+e3t1=1","e2t0+e2t1+e2t3=1","e0t2+e1t2+e3t2=1","e3t0+e3t1+e3t2=1","e0t3+e1t3+e2t3=1","e0t1+e0t2+e0t3>=1","e1t0+e1t2+e1t3>=1","e0t2+e0t3+e1t2+e1t3>=1","e2t0+e2t1+e2t3>=1","e0t1+e0t3+e2t1+e2t3>=1","e1t0+e1t3+e2t0+e2t3>=1","e0t3+e1t3+e2t3>=1","e3t0+e3t1+e3t2>=1","e0t1+e0t2+e3t1+e3t2>=1","e1t0+e1t2+e3t0+e3t2>=1","e0t2+e1t2+e3t2>=1","e2t0+e2t1+e3t0+e3t1>=1","e0t1+e2t1+e3t1>=1","e1t0+e2t0+e3t0>=1"],"goal":{"minimizer":"3*e0t1+3*e0t2+3*e0t3+3*e1t0+3*e1t2+3*e1t3+3*e2t0+3*e2t1+3*e2t3+3*e3t0+3*e3t1+3*e3t2"}})).unwrap();
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = d.certificate().unwrap();
    assert!(c.verify_against(&m, None).unwrap());
    assert!(m
        .discover(d.result.work - 1)
        .unwrap()
        .certificate()
        .is_none());
    let nietslov::goal::Answer::Extremum { value, example, .. } = &mut c.proof.answer else {
        panic!("missing edges")
    };
    assert_eq!(value, "12");
    for (name, v) in example.iter_mut() {
        *v = usize::from(matches!(name.as_str(), "e0t1" | "e1t0" | "e2t3" | "e3t2")).to_string();
    }
    assert!(!c.verify_against(&m, None).unwrap());
}
