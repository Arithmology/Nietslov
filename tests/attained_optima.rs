use nietslov::{
    api, execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
};
use serde_json::{json, Value};

fn solve(p: &str) -> Value {
    let c = discover(p, DEFAULT_BUDGET)
        .certificate
        .unwrap_or_else(|| panic!("{p}"));
    assert_eq!(c.problem, p);
    assert!(c.verify() && c.lean_source().is_ok());
    json!(c)
}

#[test]
fn public_results_bind_both_the_value_and_the_witness() {
    let spec = api::specification("construct").unwrap();
    for key in [
        "simplex",
        "quadratic_cost",
        "balance",
        "finite_image",
        "conic_slice",
        "products",
        "ordered_draw",
        "pick_residue",
        "fixed_coordinates",
    ] {
        let req = &spec[format!("{key}_example")];
        let problem = req["problem"].as_str().unwrap();
        let mut c = solve(problem);
        assert!(discover(problem, 0).certificate.is_none());
        assert_eq!(execute(req).unwrap()["certificate"], c);
        if let Some(point) = c
            .pointer_mut("/answer/example")
            .and_then(Value::as_object_mut)
        {
            *point.values_mut().next().unwrap() = json!("999");
        } else if c["answer"]["kind"] == "count" {
            c["answer"]["count"] = json!("0")
        } else {
            c["answer"]["value"] = json!("0")
        }
        let bad: Certificate = serde_json::from_value(c).unwrap();
        assert!(!bad.verify(), "{key}");
        assert!(bad.lean_source().is_err());
    }
}

#[test]
fn compare_families_to_independent_bounds() {
    assert_eq!(
        solve("Model real x,y; maximum 5-x^2-y^2")["answer"]["value"],
        "5"
    );
    for k in 1..=7 {
        let q = solve(&format!(
            "Model real u,v; u+v={}; maximum {k}-(u-1)^2-(v-1)^2",
            2 * k + 2
        ));
        assert_eq!(q["answer"]["value"], (k - 2 * k * k).to_string());
        let q = solve(&format!(
            "Model nonnegative r,s,t; r+2*s+3*t={}; maximum 6*r*s*t",
            3 * k
        ));
        assert_eq!(q["answer"]["value"], (k * k * k).to_string());
        let q = solve(&format!(
            "Model real x,y; y=x^3+x; (y+{k})*(y-{})=0; maximum 1-3*y",
            k + 1
        ));
        assert_eq!(q["answer"]["value"], (1 + 3 * k).to_string());
    }
}

#[test]
fn draw_and_pick_retain_positions_and_repeated_values() {
    for verb in ["draw", "pick"] {
        for n in 3..=9 {
            let xs = (0..n).map(|k| k / 2).collect::<Vec<_>>();
            let mut count = 0;
            for i in 0..n {
                for j in 0..n {
                    for k in 0..n {
                        if i == j || i == k || j == k || (verb == "pick" && !(i < j && j < k)) {
                            continue;
                        }
                        if xs[i] <= xs[j] && xs[k] > xs[i].max(xs[j]) {
                            count += 1;
                        }
                    }
                }
            }
            let q = solve(&format!(
                "Space {verb} a,b,c from {xs:?}; where a<=b & max(a,b)<c; count"
            ));
            assert_eq!(q["answer"]["count"], count.to_string());
        }
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn rational_product_uses_no_root_hypothesis() {
    let c = discover(
        "Model positive x,z,y; 9=2*z+3*y+x; maximum 5+6*x*y*z",
        DEFAULT_BUDGET,
    )
    .certificate
    .unwrap();
    assert!(!c.lean_source().unwrap().contains("squares :"));
    assert!(nietslov::lean::verify_goal(&c).unwrap());
}

#[test]
fn no_answer_from_relaxation_alone() {
    for s in [
        "Model real a,b; a+b=7; a<4; maximum a",
        "Model real a,b; minimum a^2-b^2",
        "Model real a,b; a+b=7; a>6; minimum a^2+b^2",
        "Model real x,y; y=x^3+x; y*(y-1)=0; y!=1; y!=0; minimum y",
        "Model real u,v,w; u^2=2; u*v=3; v^2+w^2=1; find (u*w)^2",
        "Space draw a,b,c from 1..5; where a<b; expectation max(b,c)/(a-5)",
    ] {
        assert!(discover(s, DEFAULT_BUDGET).certificate.is_none(), "{s}")
    }
}
