use nietslov::{
    execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, v: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert!(c.verify(), "{q}");
    assert_eq!(json!(c.answer)["value"], v, "{q}");
    assert!(discover(q, 0).certificate.is_none());
    c
}

#[test]
fn the_same_relation_accepts_different_observations() {
    for (q,v) in [
        ("Model real r; rate(11,4,r); find r","11/4"),
        ("Model natural n; rate(13,n,1); find n","13"),
        ("Model positive t; rate(11,t,4); find t","11/4"),
        ("Model real x; positive y; x=3; find x","3"),
        ("Model positive u; u^2=9; find u","3"),
        ("Model real x; x<2; x^2=25; find x","-5"),
        ("Model real u; u!=2; (u-2)*(u-5)=0; find u","5"),
        ("Model real v; v>=0; (v+1)*(v-3)*(v+2)=0; find v","3"),
        ("Model seq real a 4=4,3,7,9; find a(1+1)","3"),
        ("Model poly p 2; p[1+1]=1; p(1)=8; find p(1)","8"),
        ("Model poly f <=3; f(0)=1; find f(0)","1"),
        ("Model seq integer a 4=2|a(i-1)*3; real u; u=total(a); find u/2","40"),
        ("Model real y; rel pair(a,b)=b=a^2; pair(4,y); find y","16"),
        ("Model point A=4,9; point B; reflectX(A,1,B); find B.x","-2"),
        ("Model point A=2,1; point B=5,1; point C=3,7; real y; point D=2,y; parallel(A,B,C,D); find y","7")
    ] {solved(q,v);}
}

#[test]
fn guards_belong_to_existence_and_every_excluded_factor() {
    let q = "Model real d; point P=2,0; point R=5,4; distance(P,R,d); find d";
    let c = solved(q, "5");
    assert_eq!(
        c.projection.as_ref().unwrap().excluded,
        vec![("-5".to_string(), 1)]
    );
    for excluded in [
        vec![],
        vec![("-4".to_string(), 1)],
        vec![("5".to_string(), 1)],
        vec![("-5".to_string(), usize::MAX)],
    ] {
        let mut bad = c.clone();
        bad.projection.as_mut().unwrap().excluded = excluded;
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
    }
    let mut bad = c;
    bad.problem = "Model real d; d^2=(2-5)^2+(0-4)^2; find d".into();
    assert!(!bad.verify());
    let mut forged = solved("Model real x,y; x*y=6; x+y=5; x>y; find x*y", "6");
    if let Answer::Determined { example, .. } = &mut forged.answer {
        example.insert("x".into(), "2".into());
        example.insert("y".into(), "3".into());
    }
    assert!(!forged.verify());
}

#[test]
fn never_weaken_a_question_to_fit() {
    for s in [
        "real x; x^2=16; find x",
        "positive x; x^2=2; find x",
        "positive x; x=-1; find x",
        "natural x; 2*x=1; find x",
        "natural n; n=-3; find n",
        "real r; rate(0,0,r); find r",
        "real x; ratio(x,0,2,0); find x",
        "poly p 2; p[2]=0; p(0)=1; find p(0)",
        "point A=2,3; real y; midpoint(A,y,A); find y",
        "real x; x=3; find z",
        "poly sqrt 0; sqrt(-1)=7; find sqrt(-1)",
        "let a=1; let a=2; find a",
        "real a; a=1; find @{1}{2}",
        "real e; e=2; find 1e-3",
        "rel r(a,a)=; find 1",
        "rel r(a)=a=z; r(2); find 1",
        "rel r(a)=a=0; r(1,2); find 1",
        "seq real a 2=1|total(a); find a(2)",
        "seq real a 2=1|avg(a); find total(a)",
        "seq real a 2=1|a(i); find a(2)",
        "seq natural a 3=1|a(i-1)/2; find total(a)",
        "seq integer a 3=1,2,3; find a(0)",
        "seq natural a 2=1,2; find a(1/2)",
        "seq real a 65=1|a(i-1); find total(a)",
        "real x; x=2; find x/0",
        "positive x; x^2=4; x<1; find x",
        "real x; x^2=4; x!=0; find x",
        "real x; (x-1)*(x+2)=0; x*x>0; find x",
    ] {
        let q = format!("Model {s}");
        assert!(discover(&q, DEFAULT_BUDGET).certificate.is_none(), "{q}")
    }
}

#[test]
fn unrestricted_projections_keep_their_budget() {
    let q = "Determine x^5 given (x-2)^3=0";
    let d = discover(q, 1072);
    assert_eq!(json!(d.certificate.unwrap().answer)["value"], "32");
    // Both signs survive. Exact quadratic roots avoid the lattice search.
    let ambiguous = discover("Determine x given x^2=4", DEFAULT_BUDGET);
    assert!(ambiguous.certificate.is_none());
    assert_eq!(ambiguous.reason.as_deref(), Some("unresolved observation"));
    assert_eq!(ambiguous.work, 26);
}

#[test]
fn interface_and_bounded_expansion() {
    let spec = execute(&json!({"operation":"describe","name":"construct"})).unwrap();
    let example = execute(&spec["example"]).unwrap();
    assert_eq!(example["answer"]["value"], "2/5");
    let result=execute(&json!({"operation":"construct","problem":"Theory R:Rectangle; R.area=21; R.height=3; find R.width"})).unwrap();
    assert_eq!(result["answer"]["value"], "7");
    let statement=execute(&json!({"operation":"construct","problem":"Model integer u0,u1; u0>0; u1>0; sum((u0),(u1))=18; product((u0),(u1))=65; find sum((u0)^2,(u1)^2)"})).unwrap();
    assert_eq!(statement["answer"]["value"], "194");
    let model=execute(&json!({"operation":"construct","problem":"Model positive r,t; rate(18,4,r); rate(27,t,r); find t"})).unwrap();
    assert_eq!(model["answer"]["value"], "6");
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":result["certificate"]})).unwrap()
            ["valid"],
        true
    );
    let q = format!(
        "Model real a; rel r(x)={}; r(a); find a",
        vec!["x=1"; 80].join("&")
    );
    assert!(discover(&q, DEFAULT_BUDGET).certificate.is_none());
    let q = "Model real a; a^2=100; a>0; find a";
    let d = discover(q, DEFAULT_BUDGET);
    assert!(d.certificate.is_some());
    assert!(discover(q, d.work - 1).certificate.is_none());
}

#[test]
#[ignore = "requires pinned Lean"]
fn replay_models_in_lean() {
    for (q, v) in [
        ("Model positive d; d^2=25; find d", "5"),
        ("Model real t; t<0; (t+3)*(t-5)=0; find t", "-3"),
        ("Model real x; x!=2; (x-2)*(x-3)=0; find x", "3"),
        ("Model real x; x>0; x<4; (x-2)*(x-5)*(x+1)=0; find x", "2"),
        ("Model real x; positive y; x=3; find x", "3"),
        ("Model poly h <=3; h[1+1]=5; find h[2]", "5"),
        ("Model seq natural a 5=3,4|a(i-2)+a(i-1); find a(2+3)", "18"),
        ("Model seq integer a 32=1|a(i-1)+1; find total(a)", "528"),
        (
            "Model seq natural a 64=1,1|a(i-1)+a(i-2); find a(64)",
            "10610209857723",
        ),
    ] {
        assert!(lean::verify_goal(&solved(q, v)).unwrap(), "{q}")
    }
}
