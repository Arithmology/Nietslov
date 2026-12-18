use nietslov::{
    api, execute,
    goal::{discover, Certificate, DEFAULT_BUDGET, THEORY_TYPES},
    lean,
};
use serde_json::json;

fn solved(q: &str, v: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let text = d
        .interpretation
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(text.starts_with("Model "));
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert_eq!(json!(c.answer)["value"], v);
    assert!(c.verify());
    assert_eq!(
        discover(&text, d.work).certificate.unwrap().answer,
        c.answer
    );
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn concepts_are_public_and_checkable() {
    let spec = api::specification("construct").unwrap();
    assert_eq!(spec["types"], json!(THEORY_TYPES));
    let q = "Theory R:Rectangle; R.area=21; R.height=3; find R.width";
    let c = solved(q, "7");
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(result["certificate"], json!(c));
    for def in THEORY_TYPES {
        let (kind, _) = def.split_once('(').unwrap();
        let same = format!("Theory A:{kind}; find 0");
        let d = discover(&same, 0);
        assert!(d.interpretation.is_some(), "{kind} {:?}", d.reason);
    }
}

#[test]
fn definitions_are_shared_but_objects_are_distinct() {
    solved(
        "Theory type Gauge(x:real,y:real)=y=3*x+1; A,B:Gauge; A.x=2; B.x=A.y; find B.y",
        "22",
    );
    solved("Theory type Route(out:Motion,back:Motion,total:positive)=out.distance=back.distance&total=out.time+back.time; R:Route; R.total=5; R.out.speed=3; R.back.speed=2; find R.out.distance","6");
    solved(
        "Theory type Cell(a:real,b:real)=a=b+3&b=2*a; C:Cell; find C.b",
        "-6",
    );
    solved(
        "Theory x:nonnegative; y:nonnegative; x=-y; y=-x; find x+y",
        "0",
    );
    let a = "Theory x,y:real; x=1; x=y; find y";
    let b = "Theory x,y:real; x=1; y=x; find y";
    assert_eq!(discover(a, 0).interpretation, discover(b, 0).interpretation);
    for q in [a, b] {
        solved(q, "1");
    }
}

#[test]
fn retain_all_domains_and_equations() {
    for q in [
        "Theory x:nonnegative; y:positive; x=-y; y=-x; find x+y",
        "Theory x,y:real; x=y; y=x+1; find 0",
        "Theory x:positive; x=-1; find x",
        "Theory k:natural; k=1/2; find k",
        "Theory A:Square; A.side=6; A.area=35; find A.perimeter",
        "Theory A:Square; A.side=6; A.side=7; find A.side",
        "Theory A:Square; B:Box; A.side=6; B.height=-1; find A.side",
        "Theory type Gauge(x:real,y:real)=y=x^2; G:Gauge; G.y=9; find G.x",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
    let mut c = solved(
        "Theory type Gauge(x:positive,y:real)=y=x^2; G:Gauge; G.y=9; find G.x",
        "3",
    );
    c.problem = c.problem.replace("x:positive", "x:real");
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
}

#[test]
fn scoped_types_reject_capture_and_excess_expansion() {
    for q in [
        "Theory type Port(x:real)=x=z; z:real; z=3; A:Port; find A.x",
        "Theory abs:real; abs=2; type T(x:real)=x=abs(-3); t:T; find t.x",
        "Theory A:Square; A.side=3; find A_side",
        "Theory A:Square; A.side=3; find A..side",
        "Theory type Port(x:real,x:positive); A:Port; find A.x",
        "Theory type Port(x:real); A:Point; A.x=1; find A.x",
        "Theory type Port(x:Port); A:Port; find 0",
        "Theory type Square(width:real); A:Square; A.width=1; find A.width",
        "Theory A:Square; A:Point; find A.side",
        "Theory type Rec(t:Rec,s:Rec); A:Rec; find 1",
        "Theory R:Rectangle; R.width=2; find R.base",
        "Theory R:Rectangle; R.width=2; find R.width; find R.height",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert!(d.interpretation.is_none() && d.certificate.is_none(), "{q}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn residuals_replay_in_lean() {
    for (q,v) in [
        ("Theory T:RightTriangle; T.a=5; T.hypotenuse=13; find T.area","30"),
        ("Theory A,B:Motion; A.time=2; A.distance=30; A.speed=B.speed; B.distance=45; find B.time","3"),
        ("Theory type Cell(a:real,b:real)=a=b+3&b=2*a; C:Cell; find C.b","-6")
    ]{
        assert!(lean::verify_goal(&solved(q,v)).unwrap());
    }
}
