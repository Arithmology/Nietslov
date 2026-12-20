use nietslov::{
    api,
    goal::{discover, discover_with_resources, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
};

fn grid() -> String {
    api::specification("construct").unwrap()["affine_duality_example"]["problem"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn attainment_and_dual_both_bind_the_original_problem() {
    let q = grid();
    let r = discover(&q, DEFAULT_BUDGET);
    let c = r.certificate.unwrap();
    assert!(
        matches!(&c.answer,Answer::Extremum{value,identity:Some(BoundIdentity::Linear),..} if value=="41/2")
    );
    assert!(c
        .verify_with_resources(Resources::with_work(r.work - 1))
        .unwrap());
    assert!(c.lean_source().is_err());
    for edit in 0..10 {
        let mut bad = c.clone();
        let Answer::Extremum {
            value,
            example,
            weights,
            identity,
        } = &mut bad.answer
        else {
            unreachable!()
        };
        match edit {
            0 => *value = "21".into(),
            1 => {
                example.insert("e".into(), "0".into());
            }
            2 => weights[0].1 = "0".into(),
            3 => weights[0].0 = usize::MAX,
            4 => weights.push(weights[0].clone()),
            5 => weights[1].1 = "1".into(),
            6 => bad.problem = q.replace("121*l", "0*l"),
            7 => bad.problem = q.replace("minimum", "maximum"),
            8 => bad.depth = 1,
            _ => *identity = None,
        }
        assert!(!bad.verify(), "edit {edit}");
    }
}

#[test]
fn exhaustion_never_certifies_an_exclusion() {
    let q = grid();
    let result = discover_with_resources(&q, Resources::default());
    let bytes = result.resources.unwrap().peak_table_bytes;
    assert!(bytes > 0);
    let c = result.certificate.unwrap();
    let small = Resources {
        table_bytes: bytes - 1,
        ..Resources::default()
    };
    assert!(c.verify_with_resources(small).unwrap());
    let stop = discover_with_resources(&q, small);
    assert_eq!(stop.reason.as_deref(), Some("table budget exhausted"));
    assert!(stop.partial.is_none() && stop.certificate.is_none());
    let usage = stop.resources.unwrap();
    assert_eq!(usage.required_table_bytes, Some(bytes));
    assert_eq!(usage.excluded_through, None);
    let short = discover(&q, result.work - 1);
    assert!(short.certificate.is_none() && short.partial.is_none());
    assert_eq!(short.reason.as_deref(), Some("budget exhausted"));
    assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
    assert!(c
        .verify_with_resources(Resources {
            table_bytes: 0,
            ..small
        })
        .is_err());
}

#[test]
fn free_variables_slacks_duplicate_rows_and_signed_costs() {
    for s in ["x>=-4; 2*x<=u; u=1; u=1", "1=u; u>=x*2; -4<=x; u=1"] {
        let p=format!("Model real x; nonnegative a,b,c,d,e,f,g,h,z,j,k,l; let u=a+b+c+d+e+f+g+h+z+j+k+l; {s}; ");
        for (task, expected) in [
            ("minimum 3*x+2", "-10"),
            ("maximum 3*x+2", "7/2"),
            ("minimum 2-x", "3/2"),
            ("find 7*u+1", "8"),
        ] {
            let r = discover(&format!("{p}{task}"), DEFAULT_BUDGET);
            let mut c = r
                .certificate
                .unwrap_or_else(|| panic!("{task} {:?}", r.reason));
            assert!(c.verify());
            let (Answer::Extremum { value, .. } | Answer::Determined { value, .. }) = &mut c.answer
            else {
                panic!()
            };
            assert_eq!(value, expected);
            *value = "0".into();
            assert!(!c.verify());
        }
    }
}

#[test]
fn relaxation_and_a_single_witness_are_insufficient() {
    let p = "Model nonnegative a,b,c,d,e,f,g,h,z,j,k,l; a+b+c+d+e+f+g+h+z+j+k=1; ";
    for task in [
        "find a",
        "find l",
        "maximum l",
        "l>0; minimum l",
        "a<1; maximum a",
        "a=1; a=0; minimum b",
        "a*b=0; maximum a",
        "a!=0; minimum a",
    ] {
        let r = discover(&format!("{p}{task}"), DEFAULT_BUDGET);
        assert!(r.certificate.is_none(), "{task} {:?}", r.certificate);
    }
}

#[test]
fn equality_forced_only_by_opposing_inequalities() {
    let q="Model real a,b,c,d,e,f,g,h,z,j,k,l; let y=a-b+c-d+e-f+g-h+z-j+k-l; 3*y<=4; 4<=3*y; find 1-2*y";
    let r = discover(q, DEFAULT_BUDGET);
    let c = r.certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Determined{value,..} if value=="-5/3"));
    assert!(c.verify());
    assert!(discover(&q.replace("4<=", "3<="), DEFAULT_BUDGET)
        .certificate
        .is_none());
}
