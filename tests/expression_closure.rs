use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, v: &str) -> Certificate {
    let result = discover(q, DEFAULT_BUDGET);
    let c = result
        .certificate
        .unwrap_or_else(|| panic!("{q}: {:?}", result.reason));
    assert!(c.verify());
    assert_eq!(json!(c.answer)["value"], v);
    assert_eq!(c.problem, q);
    c
}

#[test]
fn same_operations_inside_a_request() {
    for (q, v) in [
        ("Space x,y in 1..3; probability det([[x,1],[y,1]])=0", "1/3"),
        (
            "Theory R:Rectangle; R.width=median(4,5,6); R.area=choose(7,3); find R.height",
            "7",
        ),
        (
            "Model real x; dot([2,4],[x,1])=10; find trace([[x,2],[5,7]])",
            "10",
        ),
        ("Space x in 0..3; sum mod(x,2)", "2"),
        ("Space a in 0..2; where a<floor(5/2); sum a*50%", "1/2"),
        ("Model poly max 1; max(0)=3; max(2)=5; find max(3)", "6"),
    ] {
        solved(q, v);
    }
    let q = "Model real x; seq real a 4=x|a(i-1)+3; a(4)=17; find mean(a)";
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(result["answer"]["value"], "25/2");
    let mut c = solved(q, "25/2");
    c.problem = q.replace("+3", "+4");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
}

#[test]
fn sequence_entries_retain_dependencies_and_domains() {
    for (q, v) in [
        ("Model real t; seq real a 3=t,t+1,t+2; find svar(a)", "1"),
        (
            "Model real x,y; seq real a 2=x,y; x*y=6; find product(a)",
            "6",
        ),
        (
            "Model real x; seq natural a 3=x|a(i-1)+1; a(2)=5; find sumsq(a)",
            "77",
        ),
        (
            "Model real x; seq real a 3=x,4,5; x=1; find sum(a(1),a(2))",
            "5",
        ),
        ("Model seq real a 3=1,3,7; find median(a)+range(a)", "9"),
        ("Model real t; seq real a 4=t,7|a(i-1)+1; find a(4)", "9"),
    ] {
        solved(q, v);
    }
}

#[test]
fn no_symbolic_rounding_or_partial_data() {
    for q in [
        "Model real x; seq real a 2=x,2; find median(a)",
        "Model real x; seq integer a 2=x,2; 2*x=3; find a(1)",
        "Model real x; seq natural a 2=x,2; x=-1; find a(1)",
        "Model real x; seq real a 4=x|mean(a); find a(4)",
        "Model real x; seq real a 4=x|a(i); find a(3)",
        "Model real x; seq real a 2=x,2; find a(x)",
        "Model seq real a 2=3,4; find gcd(a)",
        "Model seq real a 1=3; find svar(a)",
        "Model real x; seq real a 32=x|a(i-1)^2; find a(32)",
        "Model real x; find invented(1,2)",
        "Theory a:real; a=4; find a.foo(2)",
        "Theory a:real; a=3; find dot([a],[2,5])",
        "Space x in 0..3; sum mod(x,0)",
        "Space x in 1..3; probability x<mod(4,0)",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}")
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_expanded_recursions_and_inner_operations() {
    for (q, v) in [
        ("Model real u; seq real s 3=u,u+2,u+4; find pvar(s)", "8/3"),
        (
            "Model real r; seq real t 4=3,r|t(i-1)+t(i-2); t(4)=13; find sum(t)",
            "29",
        ),
        (
            "Theory R:Rectangle; R.height=3; R.width=median(6,4,8); find R.area",
            "18",
        ),
        ("Space x in 0..3; sum mod(x,2)", "2"),
        ("Space k in 1..3; expectation choose(4,2)*k", "12"),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap());
    }
}
