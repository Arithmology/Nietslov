use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn minor_conditions_include_every_row_and_column_choice() {
    let m = |k| {
        Manifest::from_value(&json!({"version":1,"unknowns":{"u":"real","v":"real"},"given":{"W":{"entries":[[1,2,"u"],[2,"v",12],[1,2,"u"]]}},"constraints":[format!("minors_zero(W,{k})")],"goal":{"find":"u+v"}})).unwrap()
    };
    // The first and last rows coincide. The same 2 by 2 matrix can occur
    // twice across choices, so count distinct constraints after projection.
    assert_eq!(m(2).compile().unwrap().matches("det(").count(), 9);
    for k in [0, 4, -1] {
        assert!(m(k).compile().is_err())
    }
    let s =
        "A real 2 by 3 matrix has rows (1,2,u), (2,v,12). Every 2 by 2 minor vanishes. Find u+v.";
    let problem = statement(s);
    let r = problem.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "10");
    assert!(c.verify_against(&problem, None).unwrap());
    assert!(problem.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("12", "14"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
}

#[test]
fn matrix_words_keep_order_and_exclusions() {
    let s="Let D=[[1,3],[0,1]] and let M be a real 2 by 2 matrix of determinant 1 with nonzero lower-left entry. Suppose DMD=MDM. Find tr(D^4 M).";
    let p = statement(s);
    let r = p.discover(DEFAULT_BUDGET).unwrap();
    assert!(r.compiled.contains("!=0"));
    let c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "-2");
    assert!(c.verify_against(&p, None).unwrap());
    let d = Manifest::Declared(Box::new(r.inferred.unwrap()));
    assert_eq!(d.compile().unwrap(), r.compiled);
    assert!(!c
        .verify_against(&statement(&s.replace("DMD", "DDM")), None)
        .unwrap());
    let mut v = json!(d);
    v["constraints"][2] = json!("matrix_equal(D,M) extra");
    assert!(Manifest::from_value(&v).unwrap().compile().is_err());
    v["constraints"][2] = json!("matrix_equal(D,M)");
    v["unknowns"]["M"]["columns"] = json!(3);
    assert!(Manifest::from_value(&v).unwrap().compile().is_err());
}

#[test]
fn an_image_must_retain_both_signs() {
    let s="J=diag(4,-4). Real 2 by 2 matrices X,Y are traceless and satisfy det X=-1, det Y=0, tr(JX)=0, tr(JY)=0, tr(XY)=5. Find the complete set of values of tr(JXY).";
    let m = statement(s);
    let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["values"], json!(["-20", "20"]));
    assert!(c.verify_against(&m, None).unwrap());
}

#[test]
fn incomplete_tables_and_inconsistent_dimensions_stay_uninterpreted() {
    let s="A unital commutative associative real algebra has basis (1,s,t). The products satisfy s^2=9, st=a+bs+ct, t^2=0. Multiplication by s has trace 3 and multiplication by t has trace 0. Determine the determinant of multiplication by s-t.";
    let m = statement(s);
    let c = m.discover(DEFAULT_BUDGET).unwrap().certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["value"], "-27");
    assert!(c.verify_against(&m, None).unwrap());
    for x in [
        s.replace(", t^2=0",""),s.replace("t^2=0","ts=0"),s.replace("st=","s**t="),s.replace("ct","cst"),
        "A real 2 by 4 array has rows (1,x,3), (2,4,6). Every 2 by 2 minor vanishes. Find x.".into(),
        "A real 2 by 3 array has rows (1,x,3), (2,4,6). Every 1 by 2 minor vanishes. Find x.".into(),
        "Let T have rows (1,0), (0,1). For real matrices A of size 2 by 3 and B of size 2 by 2, find the least squared Frobenius distance from AB to T?".into()
    ]{assert_eq!(statement(&x).compile().unwrap(),x);}
}
