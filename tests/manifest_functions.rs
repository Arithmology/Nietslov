use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::{json, Value};

fn check(m: Value, y: &str) {
    let r = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    assert_eq!(r["answer"]["value"], y, "{r}");
    assert_eq!(
        execute(&json!({"operation":"verify","manifest":m,"certificate":r["certificate"]}))
            .unwrap()["valid"],
        true
    );
}

#[test]
fn polynomial_calls_have_scope_degree_and_order() {
    let question="A real polynomial g of degree at most two satisfies g'(0)=2, g(0)=3 and g''(1)=2. Determine g(g(0)).";
    let r = execute(&json!({"operation":"manifest","manifest":{"version":1,"statement":question}}))
        .unwrap();
    check(r["inferred"].clone(), "18");
    assert_eq!(r["inferred"]["unknowns"]["g"]["max_degree"], 2);
    check(
        json!({"version":1,"unknowns":{"g":{"type":"polynomial","field":"rational","degree":2}},"constraints":["g(0)=1","g'(1)=6","g''(0)=4"],"goal":{"find":"g'(3)"}}),
        "14",
    );
    check(
        json!({"version":1,"given":{"p":{"parameter":"u","formula":"u^2+2*u"}},"goal":{"evaluate":"p(p(1))"}}),
        "15",
    );
    check(
        json!({"version":1,"statement":"A real polynomial f of degree at most three satisfies f(k)=k^2+1 for integers 0 through 3. Find f(5)."}),
        "26",
    );
}

#[test]
fn observed_and_defined_functions_have_different_roles() {
    let question = "Let f(x)=x^2-5. Find every real t with f(f(t))=0.";
    let r = execute(&json!({"operation":"manifest","manifest":{"version":1,"statement":question}}))
        .unwrap();
    assert_eq!(r["inferred"]["given"]["f"]["formula"], "x^2-5");
    assert_eq!(r["answer"]["kind"], "nested_preimages");
    let mut changed = r["certificate"].clone();
    changed["manifest"]["statement"] = json!(question.replace("x^2-5", "x^2+5"));
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":changed})).unwrap()["valid"],
        false
    );
    for s in ["Let f(x)=x^2-y. Find every real t with f(f(t))=0.",
        "A real polynomial p of degree at most 2 satisfies p(1)=5. Find p(3) modulo 7.",
        "A rational polynomial p of degree at most two satisfies p(0)=1 and p(1)=3 except at 2. Find p(3).",
        "Let b_1=1 and b_(n+1)=b_n+1 for odd n. Find b_2."] {
        let r=execute(&json!({"operation":"manifest","manifest":{"version":1,"statement":s}})).unwrap();
        assert_eq!(r["compiled"],s);assert_eq!(r["status"],"unknown");
    }
}

#[test]
fn recurrence_uses_only_preceding_entries() {
    let m = json!({"version":1,"unknowns":{"b":{"type":"sequence","domain":"integer","index":"j","initial":[2,1],"rule":"b(j+2)=b(j)+b(j+1)"}},"goal":{"find":"b(6)"}});
    check(m.clone(), "11");
    let mut finite = m.clone();
    finite["unknowns"]["b"]["through"] = json!(5);
    assert!(Manifest::from_value(&finite).unwrap().compile().is_err());
    for eq in [
        "b(j+2)=b(j+2)+1",
        "b(j+2)=b(0)",
        "b(j+2)=z(j)",
        "b(j+3)=b(j)",
        "z(j)=b(1)",
        "b(j)=j; find 9",
    ] {
        let mut bad = m.clone();
        bad["unknowns"]["b"]["rule"] = json!(eq);
        assert!(
            Manifest::from_value(&bad).unwrap().compile().is_err(),
            "{eq}"
        );
    }
    let raw="An integer sequence starts at b_1=2, b_2=1 and satisfies b_(j+2)=b_j+b_(j+1) for every positive integer j. Find b_6.";
    check(json!({"version":1,"statement":raw}), "11");
    let bad = json!({"version":1,"unknowns":{"a":{"type":"sequence","initial":[0],"domain":"real","index":"n","rule":"a(n+1)=1/a(n)"}},"goal":{"find":"a(2)"}});
    assert!(Manifest::from_value(&bad)
        .unwrap()
        .discover(DEFAULT_BUDGET)
        .unwrap()
        .certificate()
        .is_none());
}

#[test]
fn every_equation_must_belong_to_the_recovered_sequence() {
    let mut m = json!({"version":1,"given":{"I":"1..12"},"unknowns":{"f":{"type":"function","from":"I","to":"integer"}},
    "constraints":[{"forall":{"k":"I"},"where":"k>1","require":"f(k)=f(k-1)+k"},"f(1)=1"],"goal":{"find":"f(12)"}});
    check(m.clone(), "78");
    m["constraints"][1] = json!("f(1)=f(12)");
    assert!(!Manifest::from_value(&m)
        .unwrap()
        .compile()
        .unwrap()
        .starts_with("Model seq"));
    m["constraints"][1] = json!("f(1)=1");
    m["constraints"]
        .as_array_mut()
        .unwrap()
        .push(json!("f(12)<0"));
    assert!(Manifest::from_value(&m)
        .unwrap()
        .discover(DEFAULT_BUDGET)
        .unwrap()
        .certificate()
        .is_none());
}
