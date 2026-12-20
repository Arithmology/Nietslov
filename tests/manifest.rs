use nietslov::{api, execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::{json, Value};

const COLORS: &str = r#"
version: 1
given: {points: 1..n, n: 4, colors: [1,2]}
unknowns:
  c: {type: function, from: points, to: colors}
constraints:
  - forall: {a: points, b: points}
    where: a+b <= n
    require: not all_equal(c(a), c(b), c(a+b))
goal: {count: c}
"#;

fn run(m: Value) -> Value {
    execute(&json!({"operation":"manifest","manifest":m})).unwrap()
}

#[test]
fn yaml_json_and_replay_bind_the_same_problem() {
    let m = Manifest::parse(COLORS).unwrap();
    let result = run(json!(COLORS));
    assert_eq!(result, run(json!(m)));
    assert_eq!(result["answer"]["count"], "2");
    assert_eq!(
        result["compiled"].as_str().unwrap().matches(" & ").count(),
        3
    );
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    let c = d.certificate().unwrap();
    assert_eq!(result["certificate"], json!(c));
    assert!(c.verify_against(&m, None).unwrap());
    assert!(m
        .discover(d.result.work - 1)
        .unwrap()
        .certificate()
        .is_none());
    let check = |cert: Value| {
        execute(&json!({"operation":"verify","manifest":COLORS,"certificate":cert,"budget":DEFAULT_BUDGET})).unwrap()["valid"].clone()
    };
    assert_eq!(check(json!(c)), true);
    for path in ["/manifest/given/n", "/proof/answer/count", "/proof/problem"] {
        let mut bad = json!(c);
        *bad.pointer_mut(path).unwrap() = match path {
            "/manifest/given/n" => json!(5),
            "/proof/answer/count" => json!("3"),
            _ => json!("Evaluate 2"),
        };
        assert_eq!(check(bad), false);
    }
    let mut bad = json!(c);
    bad["manifest"]["statement"] = json!("a different question");
    assert_eq!(check(bad), false);
}

#[test]
fn keep_the_complete_statement_and_the_resource_contract() {
    let question = "  Find the product of 7 and 13.  ";
    let m = json!({"version":1,"statement":question});
    let result = run(m.clone());
    assert_eq!(result["compiled"], question);
    assert_eq!(result["answer"]["value"], "91");
    assert_eq!(result["certificate"]["proof"]["problem"], question);
    let zero = execute(&json!({"operation":"manifest","manifest":m,"budget":{"work":0}})).unwrap();
    assert_eq!(zero["status"], "unknown");
    assert!(zero["certificate"].is_null());
    let mut request = api::specification("manifest").unwrap()["example"].clone();
    request["strategy"] = json!("direct");
    assert!(execute(&request).is_err());
    let spec = api::specification("manifest").unwrap();
    assert_eq!(
        spec["schema"]["$schema"],
        "https://json-schema.org/draft/2020-12/schema"
    );
    assert_eq!(execute(&spec["example"]).unwrap()["answer"]["count"], "3");
}

#[test]
fn multiplicities_indices_aggregates_and_domains() {
    for (m, key, expected) in [
        (
            json!({"version":1,"given":{"a":"-1/2"},"goal":{"evaluate":"sum(i in 1..3: i^2)+a^2"}}),
            "value",
            "57/4",
        ),
        (
            json!({"version":1,"unknowns":{"x":"real","y":"real"},"constraints":["x+y=7","x*y=8"],"goal":{"find":"x^2+y^2"}}),
            "value",
            "33",
        ),
        (
            json!({"version":1,"unknowns":{"x":"positive_integer","y":"positive_integer"},"constraints":["1/x+1/y=1/10"],"goal":{"count":"all"}}),
            "count",
            "9",
        ),
        (
            json!({"version":1,"unknowns":{"x":{"type":"function","from":["1..2","2..3"],"to":"1..4","sampling":"draw"}},"constraints":["x(1,2)=1"],"goal":{"count":"all"}}),
            "count",
            "6",
        ),
        (
            json!({"version":1,"unknowns":{"x":{"type":"function","from":"1..3","to":[1,1,3,7],"sampling":"pick"}},"goal":{"expectation":"sum(i in 1..3: x(i))"}}),
            "value",
            "9",
        ),
        (
            json!({"version":1,"unknowns":{"x":"1..4","y":"1..4"},"constraints":["all_different(x,y)"],"goal":{"probability":"x>y"}}),
            "value",
            "1/2",
        ),
        (
            json!({"version":1,"goal":{"evaluate":"product(i in 1..4: i)"}}),
            "value",
            "24",
        ),
        (
            json!({"version":1,"unknowns":{"f":{"type":"function","from":"1..2","to":"positive_integer"}},"constraints":["sum(i in 1..2: 1/f(i))=1/3"],"goal":{"count":"f"}}),
            "count",
            "3",
        ),
    ] {
        let result = run(m.clone());
        assert_eq!(result["answer"][key], expected, "{m} {result}");
        assert_eq!(
            execute(&json!({"operation":"verify","certificate":result["certificate"]})).unwrap()
                ["valid"],
            true
        );
    }
}

#[test]
fn reject_ambiguous_documents_and_unsafe_expansion() {
    for text in [
        "version: 1\nversion: 1\nstatement: 3",
        "version: 1\nstatement: !read example",
        "version: 1\nstatement: question\n---\nversion: 1",
        "version: 1\nstatement: x\nhint: example",
        "version: 1\nstatement: x\nconstraints: [x=1]",
        "version: 2\nstatement: x",
        "version: 1\nstatement: ' '",
        "version: 1\ngoal: {evaluate: '3', find: '5'}",
        "version: 1\ngoal: {evaluate: '1; find 3'}",
        "version: 1\ngoal: {evaluate: 'sum(i in 1..1000000: i)'}",
        "version: 1\ngoal: {evaluate: 'sum(i in 1..2: sum(i in 1..2: i))'}",
        "version: 1\nunknowns: {x: real}\ngoal: {find: 'x+z'}",
    ] {
        assert!(
            Manifest::parse(text).and_then(|m| m.compile()).is_err(),
            "{text}"
        );
    }
    for text in [
        COLORS.replace("type: function", "type: function, strategy: direct"),
        COLORS.replace("require:", "hint: foo\n    require:"),
        COLORS.replace("c(a+b)", "c(0)"),
        COLORS.replace("c(a+b)", "c(9223372036854775807+1)"),
        COLORS.replace("c(a+b)", "c(1/0)"),
        COLORS.replace("a+b <= n", "a+b <= nonexistent"),
        COLORS.replace("a: points", "n: points"),
        COLORS.replace("count: c", "count: x"),
        COLORS.replace("a+b <= n", "a+b < 0"),
        COLORS.replace("n: 4", "n: 0"),
        COLORS.replace("n: 4", "n: 4097"),
    ] {
        assert!(
            Manifest::parse(&text).and_then(|m| m.compile()).is_err(),
            "{text}"
        );
    }
}

#[test]
fn quantified_normalization_keeps_equal_summands_and_removes_mirrors() {
    let text = COLORS.replace("n: 4", "n: 161");
    let compiled = Manifest::parse(&text).unwrap().compile().unwrap();
    assert_eq!(compiled.matches(" & ").count() + 1, 6480);
    assert_eq!(compiled.matches("!=").count(), 80);
}
