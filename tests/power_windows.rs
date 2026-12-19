use nietslov::{
    api, execute,
    goal::{discover_with_resources as solve, Answer, Resources},
};
use serde_json::json;

#[test]
fn permutations_and_reversed_equalities_preserve_the_minimum() {
    let limits = Resources {
        table_bytes: 65536,
        ..Resources::with_work(350000)
    };
    for axes in ["x,y,z,t", "t,z,y,x", "z,t,x,y", "y,t,z,x"] {
        for eq in [
            "16*x^4+26*y^4+31*z^4=t^4",
            "t^4=31*z^4+16*x^4+26*y^4",
            "26*y^4+(31*z^4+16*x^4)=t^4",
        ] {
            let q = format!("Model natural {axes}; x>0; y>0; z>0; {eq}; minimum t");
            let r = solve(&q, limits);
            let c = r.certificate.unwrap();
            assert!(matches!(&c.answer, Answer::Extremum{value,..} if value=="58"));
            assert!(c.verify_with_resources(limits).unwrap());
        }
    }
}

#[test]
fn interruption_and_valid_but_nonminimal_scaling_cannot_certify() {
    let request = api::specification("construct").unwrap()["power_window_example"].clone();
    let r = execute(&request).unwrap();
    let mut proof =
        json!({"operation":"verify","certificate":r["certificate"],"budget":request["budget"]});
    assert_eq!(execute(&proof).unwrap()["valid"], true);
    for (key, n, reason) in [
        ("work", 1, "budget exhausted"),
        ("table_bytes", 0, "table budget exhausted"),
    ] {
        let mut short = proof.clone();
        short["budget"][key] = json!(n);
        assert_eq!(execute(&short).unwrap_err(), reason);
    }
    let a = &mut proof["certificate"]["answer"];
    a["value"] = json!("116");
    for v in a["example"].as_object_mut().unwrap().values_mut() {
        *v = json!((v.as_str().unwrap().parse::<i128>().unwrap() * 2).to_string());
    }
    assert_eq!(execute(&proof).unwrap()["valid"], false);
}

#[test]
fn scaling_and_permutation_require_matching_domains() {
    // The minimum can be divisible by the prime when dividing it would
    // break a lower bound. Zero can also be the minimum on natural axes.
    let limits = Resources::with_work(500000);
    for (guards, target) in [("", "0"), ("x>=25; y>=15; z>=25; t>=55; ", "55")] {
        let q = format!("Model natural x,y,z,t; {guards}16*x^4+11*y^4+6*z^4=t^4; minimum t");
        let c = solve(&q, limits).certificate.unwrap();
        assert!(matches!(&c.answer,Answer::Extremum{value,..} if value==target));
        assert!(c.verify_with_resources(limits).unwrap());
    }
}
