use nietslov::{api, execute, goal, goal::DEFAULT_BUDGET, manifest::Manifest};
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
    assert!(execute(&json!({"operation":"verify","manifest":COLORS,"certificate":bad})).is_err());
}

#[test]
fn no_statement_or_raw_problem_can_reach_discovery() {
    for input in [
        json!({"version":1,"statement":"Find the product of 7 and 13."}),
        json!({"version":1,"statement":"Evaluate 7*13","goal":{"evaluate":"7*13"}}),
        json!({"version":1,"problem":"Evaluate 7*13"}),
        json!({"version":1,"goal":{"evaluate":"the product of 7 and 13"}}),
        json!({"version":1,"goal":{"evaluate":"1; find 3"}}),
        json!({"version":1,"goal":{"evaluate":"1","find":"3"}}),
    ] {
        for op in ["compile_manifest", "manifest"] {
            assert!(
                execute(&json!({"operation":op,"manifest":input})).is_err(),
                "{input}"
            );
        }
    }
}

#[test]
fn compile_and_discover_use_the_same_formal_input() {
    let m = json!({"version":1,"goal":{"evaluate":"7*13"}});
    let compiled = execute(&json!({"operation":"compile_manifest","manifest":m})).unwrap();
    assert_eq!(compiled["manifest"], m);
    assert!(compiled.get("answer").is_none());
    let result = run(m.clone());
    assert_eq!(compiled["compiled"], result["compiled"]);
    assert_eq!(
        result["compiled"],
        result["certificate"]["proof"]["problem"]
    );
    assert_eq!(result["answer"]["value"], "91");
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
        "version: 1\ngoal: {evaluate: 'sum(i in 1..1000000: 1/i)'}",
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

#[test]
fn quotient_models_preserve_all_domains_and_zero_exclusions() {
    let old = goal::discover("Model real r; r^2=17; find (r^2)/(r^2)", DEFAULT_BUDGET);
    assert!(old.interpretation.is_none());
    assert!(old.certificate.unwrap().verify());
    for s in [
        "Model real x; x!=0; x=0; find 1/x",
        "Model real x,y; x!=0; y=0; x+y=1; find 1/y",
        "Model real x; x!=2; x=2; find 1/x",
        "Model real x; x=2; x<0; find 1/x",
        "Model integer x; 2*x=1; find 1/x",
        "Model positive x; x=-1; find 1/x",
        "Model real x; x!=0; y=2; find 1/y",
    ] {
        assert!(
            goal::discover(s, DEFAULT_BUDGET).certificate.is_none(),
            "{s}"
        );
    }
}

#[test]
fn no_coordinate_is_lost_when_a_coefficient_vanishes() {
    let mut m = json!({"version":1,"unknowns":{"x":"0..2","y":"0..2"},
        "constraints":["x=1","coefficient(y*t^2,t,1)=0"],"goal":{"count":"all"}});
    assert_eq!(run(m.clone())["answer"]["count"], "3");
    m["unknowns"] = json!({"x":"real","y":"real"});
    m["goal"] = json!({"solve":"all"});
    assert!(Manifest::from_value(&m).unwrap().compile().is_err());
    let mut unbounded = json!({"version":1,"given":{"J":{"entries":[["x","y"]]}},
        "unknowns":{"x":"natural","y":"natural"},"constraints":["x=1"],"goal":{"count":"all"}});
    // Nothing bounds y, so that there is no count.
    let found = run(unbounded.clone());
    assert_eq!(found["reason"], "no certified finite bound");
    assert!(found["certificate"].is_null());
    unbounded["constraints"] = json!(["x=1", "J(1,2)=3"]);
    assert_eq!(run(unbounded)["answer"]["count"], "1");
}

#[test]
fn a_rational_polynomial_requires_a_rational_witness() {
    let input = |field: &str, rhs: i32| {
        json!({"version":1,
        "unknowns":{"p":{"type":"polynomial","field":field,"max_degree":0}},
        "constraints":[format!("coefficient(p(t),t,0)^2={rhs}")],"goal":{"find":"p(0)^2"}})
    };
    assert_eq!(run(input("rational", 2))["status"], "unknown");
    assert_eq!(run(input("real", 2))["answer"]["value"], "2");
    assert_eq!(run(input("rational", 4))["answer"]["value"], "4");
}

#[test]
fn scoped_expressions_never_create_extra_choices() {
    let text = r#"
version: 1
given: {I: 1..3}
unknowns:
  a: {type: function, from: I, to: 0..2}
definitions:
  energy: {value: 'sum(i in I: square(i))'}
  square: {indices: {j: I}, value: 'a(j)^2'}
constraints: ['energy=5']
goal: {count: a}
"#;
    let m = Manifest::parse(text).unwrap();
    let preview = m.inspect().unwrap();
    assert_eq!(preview.coordinates.len(), 3);
    let r = run(json!(m));
    assert_eq!(r["answer"]["count"], "6");
    assert_eq!(preview.compiled, r["compiled"]);
    for (a, b) in [
        ("a(j)^2", "energy"),
        ("a(j)^2", "a(k)"),
        ("a(j)^2", "unknown(j)"),
        ("square(i)", "square(i+1)"),
        ("a(j)^2", "square(j)"),
        ("indices: {j: I}", "indices: {a: I}"),
    ] {
        assert!(
            Manifest::parse(&text.replace(a, b))
                .unwrap()
                .compile()
                .is_err(),
            "{b}"
        );
    }
}

#[test]
fn subsets_and_global_predicates_keep_identity_and_multiplicity() {
    for labels in [vec![1, 2, 3, 4], vec![8, 2, -1, 0]] {
        let m = json!({"version":1,"given":{"V":labels},
            "unknowns":{"x":{"type":"function","from":"subsets(V,2)","to":"0..1"}},
            "constraints":[{"forall":{"T":"subsets(V,3)"},"require":"not all_equal(e in subsets(T,2): x(e))"}],
            "goal":{"count":"x"}});
        assert_eq!(run(m)["answer"]["count"], "18");
    }
    let mut m = json!({"version":1,"given":{"I":"1..3"},
        "unknowns":{"x":{"type":"function","from":"I","to":"1..4"}},
        "constraints":["strictly_increasing(x)","all_different(i in I,j in I where i<j: x(j)-x(i))"],"goal":{"count":"x"}});
    assert_eq!(run(m.clone())["answer"]["count"], "2");
    m["constraints"] = json!(["all_different(i in I: x(1))"]);
    assert_eq!(run(m)["answer"]["count"], "0");
}

#[test]
fn strict_wire_documents_and_certificate_binding() {
    for raw in [
        r#"{"operation":"manifest","manifest":{"version":1,"goal":{"evaluate":"1"},"goal":{"evaluate":"2"}}}"#,
        r#"{"operation":"manifest","manifest":{"version":1,"unknowns":{"x":"real","\u0078":"integer"},"goal":{"find":"x"}}}"#,
    ] {
        assert!(api::parse_request(raw).is_err());
    }
    let m = json!({"version":1,"goal":{"evaluate":"7*13"}});
    let c = run(m.clone())["certificate"].clone();
    for op in ["verify", "lean_source"] {
        assert!(execute(&json!({"operation":op,"manifest":null,"certificate":c})).is_err());
        assert!(execute(&json!({"operation":op,"manifest":m,"certificate":c["proof"]})).is_err());
        assert!(execute(&json!({"operation":op,"manifest":m,"certificate":c})).is_ok());
    }
    for malformed in [
        json!({"version":1,"unknowns":{"x":{"type":"function","sampling":null,"from":"1..2","to":"0..1"}},"goal":{"count":"all"}}),
        json!({"version":1,"unknowns":{"x":{"type":"sequence","domain":"integer","index":"j","initial":[1],"rule":"x(j)=x(j-1)+1"}},"given":{"M":{"entries":[["z"],[7,"z"]]}},"goal":{"find":"x(3)"}}),
    ] {
        assert!(execute(&json!({"operation":"compile_manifest","manifest":malformed})).is_err());
    }
}

#[test]
fn cardinality_needs_bit_coordinates() {
    for (domain, n) in [
        (json!([1, 0]), 6),
        (json!([1, 0, 1]), 18),
        (json!([-1, 1]), 6),
        (json!([0, 1, 2]), 24),
    ] {
        let d = json!({"version":1,"unknowns":{"b":{"type":"function","from":"1..3","to":domain}},
            "constraints":["not all_equal(b(1),b(2),b(2),b(3))"],"goal":{"count":"b"}});
        assert_eq!(run(d)["answer"]["count"], n.to_string());
    }
}

#[test]
fn interaction_grouping_follows_bound_coordinates() {
    let mut m = json!({"version":1,"given":{"I":"1..5"},
        "unknowns":{"p":{"type":"function","from":"I","to":"real"}},
        "definitions":{"gap":{"indices":{"u":"I","v":"I"},"value":"p(u)-p(v)"}},
        "goal":{"minimum":"sum(i in I,j in I where i<j: gap(i,j)^2)"}});
    let named = Manifest::from_value(&m).unwrap().compile().unwrap();
    m.as_object_mut().unwrap().remove("definitions");
    m["goal"]["minimum"] = json!("sum(i in I,j in I where i<j: (p(i)-p(j))^2)");
    let direct = Manifest::from_value(&m).unwrap().compile().unwrap();
    // The internal let identifiers may differ.
    assert!(named.contains("; let ") && direct.contains("; let "));
    assert_eq!(
        named.matches("; let ").count(),
        direct.matches("; let ").count()
    );
}

#[test]
fn image_coefficients_replay_against_the_expanded_problem() {
    let example = &api::specification("manifest").unwrap()["image_coefficients_example"];
    let result = execute(example).unwrap();
    assert_eq!(result["answer"]["values"], json!(["-4/3", "4/3"]));
    let mut m = example["manifest"].clone();
    m["given"]["n"] = json!(32);
    m["constraints"][0] = json!("(z-R)*(z+R)*(z-R)*(z+R)=0");
    let result = run(m.clone());
    let problem = result["compiled"].as_str().unwrap();
    assert!(problem.len() > 1024);
    assert_eq!(result["answer"]["values"], json!(["-32/3", "32/3"]));
    let mut request = json!({"operation":"verify","manifest":m,
        "certificate":result["certificate"],"verifier":"native"});
    let verified = execute(&request).unwrap();
    assert_eq!(verified["valid"], true);
    assert_eq!(verified["binding"], "against_input");
    request["manifest"]["given"]["n"] = json!(31);
    assert_eq!(execute(&request).unwrap()["valid"], false);
    request["manifest"] = m;
    request["certificate"]["proof"]["answer"]["values"][0] = json!("1");
    assert_eq!(execute(&request).unwrap()["valid"], false);
    request["certificate"]["proof"]["answer"]["values"][0] = json!(problem);
    assert_eq!(execute(&request).unwrap_err(), "projection string limit");
}

#[test]
fn closed_groups_cannot_hide_undefined_operands_or_unbounded_symbolic_work() {
    let example = &api::specification("manifest").unwrap()["image_coefficients_example"];
    for term in ["0*(1/(A-A))", "0*sqrt(-1)", "0*(1/z)", "0*(1/(z-z))"] {
        let mut m = example["manifest"].clone();
        m["constraints"][0] = json!(format!("(z-R)*(z+R)+{term}=0"));
        let d = run(m);
        assert_eq!(d["status"], "unknown", "{term}");
        assert!(d["answer"].is_null() && d["certificate"].is_null());
    }
    for body in [
        "z+".repeat(50) + "z",
        "(".repeat(50) + "1" + &")".repeat(50),
    ] {
        let d = goal::discover(&format!("Image z given z={body}"), DEFAULT_BUDGET);
        assert_eq!(d.reason.as_deref(), Some("expression limit"));
        assert!(d.certificate.is_none());
    }
}

#[test]
fn empty_optimizer_requires_an_exhaustive_search_of_the_bound_problem() {
    let example = &api::specification("manifest").unwrap()["empty_optimizer_example"];
    assert_eq!(execute(example).unwrap()["answer"], json!({"kind":"empty"}));
    for op in ["minimizer", "maximizer"] {
        let mut m = example["manifest"].clone();
        m["goal"] = json!({(op):"u-v"});
        let d = run(m.clone());
        assert_eq!(d["answer"], json!({"kind":"empty"}));
        let mut verify = json!({"operation":"verify","manifest":m,
            "certificate":d["certificate"],"verifier":"native"});
        assert_eq!(execute(&verify).unwrap()["valid"], true);
        assert!(
            execute(&json!({"operation":"manifest","manifest":m,"budget":0})).unwrap()
                ["certificate"]
                .is_null()
        );
        m["constraints"][0] = json!("2*u+2*v=4");
        verify["manifest"] = m.clone();
        assert_eq!(execute(&verify).unwrap()["valid"], false);
        let d = run(m);
        assert_eq!(d["answer"]["kind"], "extremum");
        verify["certificate"] = d["certificate"].clone();
        verify["certificate"]["proof"]["answer"] = json!({"kind":"empty"});
        assert_eq!(execute(&verify).unwrap()["valid"], false);
    }
}
