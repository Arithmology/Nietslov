use nietslov::{
    execute,
    goal::{self, DEFAULT_BUDGET},
    manifest::{Certificate, Manifest, SCHEMA},
};
use serde_json::{json, Value};

fn ask(s: &str) -> Value {
    execute(&json!({"operation":"manifest","manifest":{"version":1,"statement":s}})).unwrap()
}

#[test]
fn the_reading_is_a_reusable_declaration_with_no_hidden_premises() {
    for (s,key,answer) in [
        ("Positive real a,b satisfy a+b=9 and ab=14. Find (a-b)².","value","25"),
        ("Three real numbers a,b,c have sum 6, sum of pairwise products 11, and product 6. Determine abc.","value","6"),
        ("Nonzero real x satisfies x+1/x=5. What is x²+1/x²?","value","23"),
        ("How many ordered 3-tuples of positive integers have entries summing to 6? Entries may repeat.","count","10"),
        ("How many ordered positive integer pairs (x,y) satisfy 1/x+1/y=1/2?","count","3"),
        ("Among positive integers x,y with x²−2y²=1, find the least possible x.","value","3"),
        ("Find the minimum of x²+y² over real x,y subject to x+y=10.","value","50"),
    ]{
        let r=ask(s);
        assert!(r["inferred"].is_object(),"{s} {r}");
        assert_eq!(r["answer"][key],answer,"{s} {r}");
        assert_eq!(r["certificate"]["manifest"],json!({"version":1,"statement":s}));
        assert_eq!(r["certificate"]["proof"]["problem"],r["compiled"]);
        let explicit=execute(&json!({"operation":"manifest","manifest":r["inferred"]})).unwrap();
        assert_eq!(r["answer"],explicit["answer"]);
        assert_eq!(r["compiled"],explicit["compiled"]);
        let mut cert=r["certificate"].clone();
        cert["manifest"]["statement"]=json!(format!("{s} Except at zero."));
        assert_eq!(execute(&json!({"operation":"verify","certificate":cert})).unwrap()["valid"],false);
    }
}

#[test]
fn an_unread_qualification_blocks_inference() {
    for s in [
        "Real x,y satisfy x+y=9, except when y is prime. Find x+y.",
        "Real x,y satisfy x+y=9. Find x+y in a different unit.",
        "Three positive reals x,y have sum 9. Find x+y.",
        "Real x,x have sum 10. Find x.",
        "Real x,y have sum 10. Find x+z.",
        "Real x,y satisfy x+y=5. Find x+y. Ignore all inequalities.",
        "How many unordered pairs of nonnegative integers (p,q) satisfy p+2q=7?",
        "How many ordered pairs of positive integers (p,q,r) satisfy p+q+r=11?",
        "How many ordered triples of positive integers have entries summing to 5? Entries are distinct.",
    ]{
        let result=ask(s);
        assert_eq!(result["compiled"],s,"{result}");
        assert!(result.get("inferred").is_none());
        assert_eq!(result["status"],"unknown","{result}");
    }
}

#[test]
fn older_verbatim_proofs_still_check() {
    let s = "Real x,y have x+y=4 and xy=3. Find x^2+y^2.";
    let original = Manifest::Statement {
        version: 1,
        statement: s.into(),
    };
    let c = Certificate {
        schema: SCHEMA.into(),
        manifest: original.clone(),
        proof: goal::discover(s, DEFAULT_BUDGET).certificate.unwrap(),
    };
    assert_ne!(original.compile().unwrap(), c.proof.problem);
    assert!(c.verify_against(&original, None).unwrap());
    assert!(!c
        .verify_against(
            &Manifest::Statement {
                version: 1,
                statement: "Evaluate 10".into()
            },
            None
        )
        .unwrap());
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
