use nietslov::{
    api, execute,
    goal::{discover, discover_direct, Answer, CompositionPlan, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

const PRODUCT: &str = "Model real a,b,c; a+b+c=9; a>=3; b+c>=6; find a*(b+c)";
const BASIS: &str = "Model real a,b,c; a+b+c=9; a>=3; b+c>=6; observables";

#[test]
fn the_basis_spans_every_fixed_linear_observation() {
    let request = &api::specification("construct").unwrap()["observables_example"];
    assert_eq!(request["problem"], BASIS);
    let response = execute(request).unwrap();
    let d = discover(BASIS, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    assert_eq!(response["certificate"], json!(c));
    assert_eq!(
        response["answer"],
        json!({
            "kind":"observables","variables":["a","b","c"],
            "basis":[[["1","0","0"],"3"],[["0","1","1"],"6"]],
            "free_columns":[2], "points":[["3","6","0"],["3","5","1"]]
        })
    );
    assert!(c.verify());
    for q in [
        "Model real a,b,c; 2*a+2*b+2*c=18; b+c>=6; a>=3; observables",
        "Model real a,b,c; a=3; b+c=6; 2*b+2*c=12; observables",
    ] {
        assert_eq!(
            discover(q, DEFAULT_BUDGET).certificate.unwrap().answer,
            c.answer
        );
    }
    for (q, n, free) in [
        ("Model real x,y; x+y=10; observables", 1, vec![1]),
        ("Model real x,y; x+y=1; x>=0; y>=0; observables", 1, vec![1]),
        (
            "Model real x,y; x>1; y>2; x+y<31/10; observables",
            0,
            vec![0, 1],
        ),
        ("Model real x,y; observables", 0, vec![0, 1]),
        (
            "Model real x,y; 3*x+3*y=2; x>=1/3; y>=1/3; observables",
            2,
            vec![],
        ),
        (
            "Model real x,y,z; x>=y; y>=z; z>=x; observables",
            2,
            vec![2],
        ),
    ] {
        let c = discover(q, DEFAULT_BUDGET)
            .certificate
            .unwrap_or_else(|| panic!("{q}"));
        assert!(c.verify());
        let Answer::Observables {
            basis,
            free_columns,
            points,
            ..
        } = c.answer
        else {
            panic!()
        };
        assert_eq!(basis.len(), n);
        assert_eq!(free_columns, free);
        assert_eq!(points.len(), free.len() + 1);
    }
}

#[test]
fn reduce_polynomials_only_after_previous_search_is_inconclusive() {
    assert!(discover_direct(PRODUCT, DEFAULT_BUDGET)
        .certificate
        .is_none());
    for (q, value) in [
        (PRODUCT, "18"),
        (
            "Model real a,b,c; a+b+c=9; a>=3; b+c>=6; find a^2+(b+c)^2",
            "45",
        ),
        ("Model real x,y; x+y=10; x>=5; y>=5; find x^3+y^3", "250"),
        ("Model real x,y; 3*x+3*y=2; x>=1/3; y>=1/3; find x*y", "1/9"),
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(matches!(&c.answer, Answer::Determined{value:v,..} if v==value));
        assert_eq!(
            c.composition.as_ref().unwrap().plan,
            CompositionPlan::Observables
        );
        assert!(c.verify());
    }
    let old = discover("Model real x,y; x+y=10; x>=5; y>=5; find x", DEFAULT_BUDGET);
    assert_eq!(
        old.certificate.unwrap().composition.unwrap().plan,
        CompositionPlan::Bounds
    );
    for q in [BASIS, PRODUCT] {
        let d = discover(q, DEFAULT_BUDGET);
        assert_eq!(
            discover(q, d.work).certificate.unwrap().answer,
            d.certificate.unwrap().answer
        );
        for b in [0, d.work - 1] {
            let r = discover(q, b);
            assert!(r.certificate.is_none() && r.work <= b);
            assert_eq!(r.reason.as_deref(), Some("budget exhausted"));
        }
    }
}

#[test]
fn abstain_on_empty_unsupported_and_varying_models() {
    for q in [
        "Model real x; x>2; x<=2; observables",
        "Model real x; x=1; x=2; observables",
        "Model real x; x!=0; observables",
        "Model integer x; x=2; observables",
        "Model real x; x^2=1; observables",
        "Model real x; x^2<=1; observables",
        "Model real a,b,c; a+b+c=9; a>=3; b+c>=6; find b*c",
        "Model real a,b,c; a+b+c=9; a>=2; b+c>=6; find a*(b+c)",
        "Model real a,b,c; a+b+c=9; a>3; b+c>=6; find a*(b+c)",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn replay_binds_the_basis_its_completeness_and_the_original_problem() {
    let c = discover(BASIS, DEFAULT_BUDGET).certificate.unwrap();
    for change in 0..6 {
        let mut bad = c.clone();
        let Answer::Observables {
            basis,
            free_columns,
            points,
            ..
        } = &mut bad.answer
        else {
            panic!()
        };
        match change {
            0 => basis.clear(),
            1 => basis[1].0[1] = "2".into(),
            2 => points[1] = points[0].clone(),
            3 => free_columns.clear(),
            4 => bad.composition = None,
            _ => bad.problem = BASIS.replace("a>=3", "a>=2"),
        }
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
    }
    let mut bad = discover(PRODUCT, DEFAULT_BUDGET).certificate.unwrap();
    bad.problem = PRODUCT.replace("find", "maximum");
    assert!(!bad.verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_relations_and_independent_feasible_displacements() {
    for q in [
        BASIS,
        PRODUCT,
        "Model real x,y; x+y=1; x>=0; y>=0; observables",
        "Model real x,y; x>1; y>2; x+y<31/10; observables",
        "Model real x,y; 3*x+3*y=2; x>=1/3; y>=1/3; observables",
        "Model real x,y; 3*x+3*y=2; x>=1/3; y>=1/3; find x*y",
        "Model real x,y,z; x>=y; y>=z; z>=x; observables",
        "Model real x,y; x<=-1/3; x>=-1/3; find x^3",
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap(), "{q}");
    }
}
