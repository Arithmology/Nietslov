use nietslov::{
    execute,
    goal::{discover, discover_direct, Answer, Certificate, CompositionPlan, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

const ABS: &str = "Determine abs(x+y) given x^2+y^2=65; x*y=28";
const LINK: &str = concat!(
    "Determine (x+y)^3*(u+v)^3 given x^2+y^2=5; x*y=2; z^2+w^2=25; z*w=12; ",
    "u^2+v^2=45; u*v=18; (x+y)*(z+w)=21; (z+w)*(u+v)=63"
);
const MIN: &str = "Determine min(x,y) given x+y=11; x*y=28";

fn composed(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(q, c.problem);
    assert!(c.composition.is_some() && c.verify());
    assert!(d.work <= DEFAULT_BUDGET);
    assert!(discover(q, 0).certificate.is_none());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(
        discover(q, d.work - 1).certificate.is_none(),
        "{q} work {}",
        d.work
    );
    c
}

#[test]
fn exact_answers_without_fixing_every_coordinate() {
    for (q, v) in [
        (ABS, "11"),
        (MIN, "4"),
        (LINK, "19683"),
        (
            "Determine (x+y)^4+(z+w)^4 given x^2+y^2=65; x*y=28; z^2+w^2=85; z*w=42",
            "43202",
        ),
        (
            "Determine (x+y)^32 given x^2+y^2=65; x*y=28",
            "2111377674535255285545615254209921",
        ),
        ("Determine abs(x) given 4*x^2=9", "3/2"),
        ("Determine abs(x*y) given (x*y)^2=16", "4"),
        ("Determine abs(x*z+x*w+y*z+y*w) given x+y=7; z+w=3", "21"),
        ("Determine gcd(x,y) given x+y=11; x*y=28", "1"),
        ("Determine sqrt(x^2) given x^2=4", "2"),
        (
            "Determine abs(x-y) given x+y=8; x*y=15 over nonnegative integers",
            "2",
        ),
        ("Determine mod(abs(x),3) given x^2=25", "2"),
    ] {
        assert!(
            discover_direct(q, DEFAULT_BUDGET).certificate.is_none(),
            "{q}"
        );
        let c = composed(q);
        assert_eq!(json!(c.answer)["value"], v, "{q}");
    }
    let c = composed(LINK);
    let proof = c.composition.unwrap();
    assert_eq!(proof.plan, CompositionPlan::Shared);
    assert_eq!(proof.steps.len(), 3);
    assert_eq!(proof.steps[0].values, ["-3", "3"]);
    assert_eq!(proof.steps[1].values, ["-7", "7"]);
    assert_eq!(proof.steps[2].values, ["-9", "9"]);
}

#[test]
fn ambiguity_and_emptiness_have_different_meanings() {
    for (q, vs) in [
        ("Image abs(x) given x^2+y^2=65; x*y=28", vec!["4", "7"]),
        ("Image min(x,y) given x^2=4; y^2=9", vec!["-3", "-2", "2"]),
        ("Image x given x^2=4 over 0..4", vec!["2"]),
        (
            "Image x given x=2; x^2=4 over nonnegative integers",
            vec!["2"],
        ),
        ("Image max(x,y) given x+y=4 over 0..4", vec!["2", "3", "4"]),
        ("Image min(x,y) given x^2=1; y^2=4; x+y=8", vec![]),
        ("Image abs(x) given x^2=4; z=3; z=7", vec![]),
    ] {
        let c = composed(q);
        let Answer::Image { values, examples } = c.answer else {
            panic!()
        };
        assert_eq!(values, vs);
        assert_eq!(examples.len(), values.len());
        if vs.len() != 1 {
            assert!(discover(&q.replace("Image ", "Determine "), DEFAULT_BUDGET)
                .certificate
                .is_none())
        }
    }
    for q in [
        "Determine sqrt(x) given x^2=4",
        "Determine 0*sqrt(x) given x^2=4",
        "Determine abs(x) given x^2=2",
        "Determine abs(x) given x*y=1",
        "Determine 0*mod(x,0) given x=3",
        "Determine factorial(x) given x^2=9",
        "Determine abs(x) given x^2=4 over the reals",
        "Determine abs(x) given x=2; z=3; z=7",
        "Determine min(x,y) given x^2=4; y^2=9; x+y=1; z=0; z=1",
        "Determine abs(x) given x^2=4 assuming x>0",
        "Determine abs(x) given x=1;",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

fn rejected(c: &Certificate) {
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
    let reply = execute(&json!({"operation":"verify","certificate":c})).unwrap();
    assert_eq!(reply["valid"], false);
}

#[test]
fn replay_binds_every_case_to_its_parent_and_to_the_final_claim() {
    let original = composed(MIN);
    for edit in 0..10 {
        let mut c = original.clone();
        let steps = &mut c.composition.as_mut().unwrap().steps;
        match edit {
            0 => {
                steps.pop();
            }
            1 => steps.push(steps[0].clone()),
            2 => steps.swap(1, 2),
            3 => {
                steps[0].values.pop();
                steps[0].examples.pop();
            }
            4 => steps[1].projection.multipliers.clear(),
            5 => {
                steps[0].examples[0].insert("x".into(), "9".into());
            }
            6 => c.problem = MIN.replace("min", "max"),
            7 => c.problem = MIN.replace("11", "12"),
            8 => c.depth = 1,
            _ => {
                c.projection = discover_direct("Image x given x=1", DEFAULT_BUDGET)
                    .certificate
                    .unwrap()
                    .projection
            }
        }
        rejected(&c);
    }
    let mut c = composed(LINK);
    c.problem = LINK.replace("=63", "=-63");
    rejected(&c);
    let mut c = composed(ABS);
    let Answer::Determined { example, .. } = &mut c.answer else {
        panic!()
    };
    example.clear();
    rejected(&c);
    let mut c = composed("Image max(x,y) given x+y=4 over 0..4");
    if let Answer::Image { values, examples } = &mut c.answer {
        values.pop();
        examples.pop();
    }
    rejected(&c);
}

#[test]
fn public_contract_and_replay_limits() {
    let request =
        nietslov::api::describe()["operations"]["construct"]["composition_example"].clone();
    assert_eq!(request["problem"], ABS);
    let result = execute(&request).unwrap();
    let mut control = request;
    control["strategy"] = json!("direct");
    assert_eq!(execute(&control).unwrap()["status"], "unknown");
    let cert = &result["certificate"];
    let replay = execute(&json!({"operation":"verify","certificate":cert})).unwrap();
    assert_eq!(replay["valid"], true);
    assert_eq!(replay["answer"], result["answer"]);
    assert_eq!(replay["problem"], ABS);
    let mut oversized = cert.clone();
    oversized["composition"]["steps"] = json!(vec![&cert["composition"]["steps"][0]; 129]);
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":oversized})).unwrap()["valid"],
        false
    );
    let mut malformed = cert.clone();
    malformed["composition"]["steps"][0]["projection"]["powers"][0] = json!(usize::MAX);
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":malformed})).unwrap()["valid"],
        false
    );
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_the_original_conclusion() {
    for q in [
        ABS,
        MIN,
        LINK,
        "Image x given x+y=2 over 0..2",
        "Image min(x,y) given x^2=1; y^2=4; x+y=8",
        "Image abs(x) given x^2=4; z=3; z=7",
        "Determine gcd(x,y) given x+y=11; x*y=28",
        "Determine ceil(x)+floor(x) given 2*x=3",
        "Determine factorial(x)+binom(x,2) given x=4",
        "Image median(x,y,0) given x^2=4; y^2=9",
        "Image abs(x) given x^2+y^2=65; x*y=28",
        "Determine abs(x-y) given x+y=8; x*y=15 over nonnegative integers",
        "Image max(x,y) given x+y=4 over 0..4",
        "Determine sqrt(x^2) given x^2=4",
        "Determine mod(abs(x),3) given x^2=25",
    ] {
        assert!(lean::verify_goal(&composed(q)).unwrap(), "{q}");
    }
}
