use nietslov::{
    execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.projection.is_some());
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert!(discover(q, d.work - 1).certificate.is_none());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    c
}

#[test]
fn coalesce_only_after_finding_real_witnesses() {
    let q = "Determine x^8+y^8 given x^2+y^2=5; x*y=2";
    assert_eq!(json!(solved(q).answer)["value"], "257");
    let q = "Image (x+y)^2 given x^2=1; y^2=1";
    assert_eq!(json!(solved(q).answer)["values"], json!(["0", "4"]));
    let q = "Determine x^5 given (x-2)^3=0";
    assert_eq!(json!(solved(q).answer)["value"], "32");
    let q = "Determine (x*y)^7 given (x*y-3)^2=0";
    assert_eq!(json!(solved(q).answer)["value"], "2187");
    let q = "Image x given x*y=1; x*y=2";
    assert_eq!(json!(solved(q).answer)["values"], json!([]));
}

#[test]
fn no_spurious_or_missing_values() {
    for (q, values) in [
        ("Image a+b given a^2=4; b^2=9", vec!["-5", "-1", "1", "5"]),
        (
            "Image x given x^2+y^2=13; x*y=6",
            vec!["-3", "-2", "2", "3"],
        ),
        ("Image x*y given (x*y-1)*(x*y+2)=0", vec!["-2", "1"]),
        ("Image x given (2*x+1)*(3*x-5)=0", vec!["-1/2", "5/3"]),
        ("Image a+b given a+b=2", vec!["2"]),
        ("Image x+y given x+y=1; x-y=4", vec!["1"]),
        ("Image x+y given (x+y)^2=4", vec!["-2", "2"]),
        ("Image 1 given x=7", vec!["1"]),
        ("Image x given x=1; y^13*(1-z)=0", vec!["1"]),
        ("Image x given x=1; y^13*(1-z^14)=0", vec!["1"]),
        ("Image x^2+y given x^2+y=6", vec!["6"]),
        ("Image x given x^2=1", vec!["-1", "1"]),
        ("Image y+x^2 given y+x^2=6", vec!["6"]),
    ] {
        let c = solved(q);
        assert_eq!(json!(c.answer)["values"], json!(values));
        assert_eq!(
            execute(&json!({"operation":"construct","problem":q})).unwrap()["certificate"],
            json!(c)
        );
    }
}

#[test]
fn never_claim_completeness_from_samples() {
    for q in [
        "Image x given x*y^2=1",
        "Image x given x^2=2",
        "Image x given (x-8)*(x^2-3)=0",
        "Image x given x^2=4 over 4..0",
        "Determine x given x^2=4",
        "Determine x^2 given x^2=2",
        "Determine x given x=1; x=9",
        "Image y given x^2=y",
        "Image 1/x given x=0",
        "Image x given x^2=4 assuming x is positive",
        "Image x given x=2; x^2=4 over nonnegative reals",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn replay_checks_identity_coverage_and_each_witness() {
    let good = solved("Image x given (x-1)*(x+2)=0");
    let reject = |c: Certificate| {
        assert!(!c.verify());
        assert!(c.lean_source().is_err());
    };
    let mut c = good.clone();
    c.problem = "Image x given (x-1)*(x+3)=0".into();
    reject(c);
    let mut c = good.clone();
    c.projection = None;
    reject(c);
    let mut c = good.clone();
    if let Answer::Image { values, examples } = &mut c.answer {
        values.pop();
        examples.pop();
        c.projection.as_mut().unwrap().powers.pop();
    }
    reject(c);
    let mut c = good.clone();
    if let Answer::Image { examples, .. } = &mut c.answer {
        examples.swap(0, 1);
    }
    reject(c);
    for value in ["1/0", "0", "2^4", "3 : K) := by sorry --", "1/1"] {
        let mut c = good.clone();
        if let Answer::Image { values, .. } = &mut c.answer {
            values[1] = value.into();
        }
        reject(c);
    }
    let mut c = good.clone();
    c.projection.as_mut().unwrap().powers[0] = usize::MAX;
    reject(c);
    let mut c = good.clone();
    c.projection.as_mut().unwrap().multipliers[0][0].0[0] = usize::MAX;
    reject(c);
    let mut c = good.clone();
    c.projection.as_mut().unwrap().multipliers.clear();
    reject(c);
    let mut c = solved("Determine x^4 given x^2=49");
    c.problem += " over 0..1";
    reject(c);
    let mut invalid = json!(good);
    invalid["projection"]["multipliers"] = json!(vec![0; 65536]);
    let bad = json!({"operation":"verify","certificate":invalid});
    assert!(execute(&bad).unwrap_err().contains("size limit"));
    let mut redundant = solved("Image x given x=x; x=1");
    redundant.projection.as_mut().unwrap().multipliers[0].push((vec![64, 64], "1".into()));
    reject(redundant);
    let mut c = good.clone();
    let w = &mut c.projection.as_mut().unwrap().multipliers[0];
    w.push(w[0].clone());
    reject(c);
    let old = discover("Solve 2x=3", DEFAULT_BUDGET).certificate.unwrap();
    assert!(json!(old).get("projection").is_none());
    assert!(serde_json::from_value::<Certificate>(json!(old))
        .unwrap()
        .verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_both_inclusions() {
    for q in [
        "Image x+y given x^2+y^2=25; x*y=12",
        "Image x given x*y=1; x*y=2",
        "Determine x^4 given x^2=49",
        "Image a+b given a^2=4; b^2=9",
        "Image (u+v)^2 given u+v=choose(5,2)",
        "Image x given x^2=1; x^2=1",
        "Image x-1 given x=1",
        "Determine a+b+c+d+e+f given (a+b+c+d+e+f)^2=0",
        "Determine (x+y+z+w)^4 given (x+y+z+w)^4=1",
        "Image x given y=x^2; z=y^2; z^2=0",
        "Determine x^6+z^6+y^6+w^6 given x^2+y^2=85; x*y=18; z^2+w^2=34; z*w=15",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap(), "{q}");
    }
}

#[test]
fn every_exception_needs_a_vanishing_coefficient_and_nonzero_residual() {
    for (q, xs) in [
        ("Image x given x*y=1", vec!["0"]),
        ("Image y given x=y", vec![]),
        ("Image x given (x-4)^2*y=x-4", vec![]),
        (
            "Image x given (2*x+1)*(x-3)*y=x-3; (x+5)*z=2",
            vec!["-5", "-1/2"],
        ),
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        let mut c = d
            .certificate
            .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
        assert_eq!(json!(c.answer), json!({"kind":"cofinite","excluded":xs}));
        assert!(c.verify());
        assert!(discover(q, d.work - 1).certificate.is_none());
        c.answer = Answer::Cofinite {
            excluded: vec!["9".into()],
        };
        assert!(!c.verify());
    }
}

#[test]
fn no_cofinite_claim_for_coupled_fibres_or_unsplit_coefficients() {
    for q in [
        "Image x given (x^2-2)*y=1",
        "Image x given x*y=1; y=x",
        "Image x given x*y*z=1",
        "Image x given x^2=x",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert!(!matches!(
            d.certificate.map(|c| c.answer),
            Some(Answer::Cofinite { .. })
        ));
    }
    let mut c = discover("Image x given (x+3)*y=1", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    c.answer = Answer::Cofinite { excluded: vec![] };
    assert!(!c.verify());
}

#[test]
fn low_degree_image_replays_large_witnesses_and_rejects_substitutions() {
    let mut c = solved("Image x given (10^23)^2*x=7; y*(x+1)=1");
    let Answer::Image { values, examples } = &mut c.answer else {
        panic!()
    };
    assert_eq!(values, &[format!("7/1{}", "0".repeat(46))]);
    examples[0].insert("y".into(), "1".into());
    assert!(!c.verify());
}
