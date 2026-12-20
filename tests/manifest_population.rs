use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::{json, Value};

fn check(m: Value, value: &str) -> Value {
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    assert_eq!(a["answer"]["value"], value, "{m}");
    let cert = &a["certificate"];
    let valid = |q: &Value| {
        execute(&json!({"operation":"verify","manifest":q,"certificate":cert,"verifier":"native"}))
            .unwrap()["valid"]
            == true
    };
    assert!(valid(&m));
    assert!(!valid(
        &json!({"version":1,"statement":"Draw from a different population."})
    ));
    let input = Manifest::parse(&m.to_string()).unwrap();
    assert!(input.discover(0).unwrap().certificate().is_none());
    if let Some(d) = a.get("inferred") {
        let direct = Manifest::parse(&d.to_string())
            .unwrap()
            .discover(DEFAULT_BUDGET)
            .unwrap();
        assert_eq!(a["compiled"], direct.compiled);
        assert_eq!(a["work"], direct.result.work);
    }
    a
}

#[test]
fn observed_values_do_not_identify_physical_positions() {
    for labels in ["2,2,2,6", "2,6,2,2"] {
        let text=format!("Four tickets have labels {labels}. Choose a uniform two-ticket subset and sort its labels L<=H. Find the expected value of H-L.");
        let a = check(json!({"version":1,"statement":text}), "2");
        assert_eq!(a["inferred"]["unknowns"]["x"]["to"], json!([2, 2, 2, 6]));
        assert_eq!(a["inferred"]["unknowns"]["x"]["sampling"], "pick");
    }
    for (how, expected) in [("with", "1/2"), ("without", "2/3")] {
        let text=format!("An urn has two red and one blue balls. Two balls were drawn uniformly {how} replacement. Given that at least one is red, what is the probability that at least one is blue?");
        check(json!({"version":1,"statement":text}), expected);
    }
}

#[test]
fn signed_parity_and_divisibility_agree_with_explicit_residues() {
    let conditional = |condition: &str, expected: &str| {
        let text = format!("Four tickets have labels -2,-1,0,2. Choose a uniform two-ticket subset. Given that their sum is {condition}, what is the expected sum?");
        check(json!({"version":1,"statement":text}), expected)
    };
    for (words, residue, expected) in [
        ("odd", "1 modulo 2", "-1"),
        ("divisible by 3", "0 modulo 3", "-3/2"),
    ] {
        assert_eq!(
            conditional(words, expected)["compiled"],
            conditional(residue, expected)["compiled"]
        );
    }
}

#[test]
fn membership_is_conjunctive_and_the_condition_fixes_the_denominator() {
    let input = json!({"version":1,"given":{"blue":1,"red":2},
        "unknowns":{"f":{"type":"function","from":"1..2","to":[1,2,1,1],"sampling":"draw"}},
        "constraints":["contains_all(f,blue)"],"goal":{"probability":"contains_all(f,red,blue)"}});
    check(input, "1/2");
    for invalid in [
        "contains_all(f)",
        "contains_all(f,missing)",
        "contains_all(f,1) or f(1)=0",
        "contains_all(blue,1)",
    ] {
        let q = json!({"version":1,"unknowns":{"f":{"type":"function","from":"1..2","to":"1..5"}},"goal":{"probability":invalid}});
        assert!(Manifest::parse(&q.to_string()).unwrap().compile().is_err());
    }
}

#[test]
fn never_guess_a_replacement_rule_alias_or_omitted_qualification() {
    for s in [
        "Four tickets have labels 2,2,3. Choose a uniform two-ticket subset. What is the expected sum?",
        "Four tickets have labels 2,2,3,7. Choose a uniform two-ticket subset and sort its labels a<b. What is the expected value of b-a?",
        "Four tickets have labels 2,2,3,7. Choose a uniform two-ticket subset and sort its labels a<=b. What is the expected value of B-a?",
        "Four tickets have labels 2,2,3,7. Choose a uniform two-ticket subset. Given an odd sum or maximum at least 3, find the expected sum.",
        "An urn has one red and two blue balls. Two balls were drawn uniformly. What is the probability that at least one is blue?",
        "An urn has 65536 red and two blue balls. Two balls were drawn uniformly with replacement. What is the probability that at least one is blue?",
        "An urn has one red and two blue balls. Two balls were drawn uniformly with replacement. What is the probability all three colors occur?",
    ] {
        let m=Manifest::Statement{version:1,statement:s.into()};
        assert_eq!(m.compile().unwrap(),s);
    }
}
