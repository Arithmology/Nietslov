use nietslov::goal::{discover, Answer, BoundIdentity, DEFAULT_BUDGET};

const JOIN:&str="Model natural a,b,c,d,p,q,r,s,t; a>0; b>0; c>0; d>0; a^2+b^2=p^2; b^2+c^2=q^2; c^2+d^2=r^2; d^2+a^2=s^2; a<=t; b<=t; c<=t; d<=t; minimum t";
const SUM: &str = "Model natural u,v,w,t; u>0; v>0; w>0; u^2+2*v^2+3*w^2=t^2; minimum t";
const BITS: &str = "Space a,b,c,d,e,f,g,h,j in 0..1; where a+b!=c+d & a+b!=e+f & c+d!=e+f; count";

#[test]
fn attainment_alone_cannot_certify_a_minimum() {
    let result = discover(JOIN, DEFAULT_BUDGET);
    assert_eq!(result.factorization.unwrap().forced, 4);
    let mut c = result.certificate.unwrap();
    assert!(c.verify());
    assert!(c.lean_source().is_err());
    let Answer::Extremum {
        value,
        example,
        identity,
        ..
    } = &mut c.answer
    else {
        panic!()
    };
    assert_eq!(*identity, Some(BoundIdentity::Sublevel));
    assert_eq!(value, "4");
    // All constraints still hold with this strictly looser upper bound.
    *value = "5".into();
    example.insert("t".into(), "5".into());
    assert!(!c.verify());
    let short = discover(JOIN, result.work - 1);
    assert!(short.certificate.is_none());
    assert_eq!(short.reason.as_deref(), Some("budget exhausted"));
}

#[test]
fn joins_preserve_guards_domains_and_output_coordinates() {
    for s in [
        JOIN.replace("s^2", "r^2"),
        JOIN.replace("d<=t; ", ""),
        JOIN.replace("natural", "positive"),
        JOIN.replace("a<=t", "a<t"),
        JOIN.replace("s^2", "s^2+t"),
        JOIN.replace("a>0", "a>0 | d=0"),
        JOIN.replace("b>0", "b>0; a=2"),
        JOIN.replace("p^2", "p^2; p=4"),
        JOIN.replace("c,d", "c,c"),
    ] {
        assert!(discover(&s, DEFAULT_BUDGET).certificate.is_none(), "{s}");
    }
    let swapped = JOIN
        .replace("a^2+b^2=p^2", "p^2=b^2+a^2")
        .replace("d<=t", "t>=d")
        .replace("a>0", "a>=4");
    let c = discover(&swapped, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert!(matches!(c.answer,Answer::Extremum{ref value,..} if value=="4"));
}

#[test]
fn additive_fibres_use_the_original_domain() {
    let result = discover(SUM, DEFAULT_BUDGET);
    assert_eq!(result.factorization.unwrap().additive_terms, 3);
    let mut c = result.certificate.unwrap();
    assert!(c.verify());
    let Answer::Extremum { example, value, .. } = &mut c.answer else {
        panic!()
    };
    assert_eq!(value, "3");
    example.insert("v".into(), "0".into());
    assert!(!c.verify());
    for problem in [
        SUM.replace("3*w^2", "3*v^2"),
        SUM.replace("t^2", "t^3"),
        SUM.replace("w>0", "w>0; w=u"),
        SUM.replace("natural", "real"),
    ] {
        let d = discover(&problem, DEFAULT_BUDGET);
        assert!(d.factorization.is_none(), "{problem}");
    }
    let zero = SUM.replace("u>0; v>0; w>0; ", "");
    let c = discover(&zero, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert!(matches!(c.answer,Answer::Extremum{ref value,..} if value=="0"));
}

#[test]
fn compact_only_complete_distinctness_graphs() {
    for (s, n, k) in [
        (BITS.to_owned(), "96", 3),
        (BITS.replace("c+d!=e+f", "c+d!=a+b"), "208", 0),
        (BITS.replace("c+d!=e+f", "c+d!=c+d"), "0", 0),
    ] {
        let d = discover(&s, 512);
        assert_eq!(d.factorization.unwrap().all_different, k);
        let c = d.certificate.unwrap();
        assert!(c.verify());
        assert_eq!(c.answer, Answer::Count { count: n.into() });
    }
    assert!(discover(BITS, 511).certificate.is_none());
}

#[test]
fn shared_arithmetic_preserves_aliases_powers_multiplicity_and_shape() {
    let s="Space a,b,c,d,e,f,g,h,j in [1]; x in [-2,-2,3]; let l=x+a; let r=l*l; where max(r,1)=1; count";
    let c = discover(s, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert_eq!(c.answer, Answer::Count { count: "2".into() });
    let matrix = "Space a,b,c,d,e,f,g,h,j in 0..1; maximum det([[a,b,c],[d,e,f],[g,h,j]])";
    let c = discover(matrix, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert_eq!(c.answer, Answer::Value { value: "2".into() });
    for bad in [
        matrix.replace("h,j]]", "h]]"),
        s.replace("l*l", "r*r"),
        s.replace("l*l", "l*l; let r=0"),
        s.replace("l*l", "l/0"),
        s.replace("l*l", "(l^32)^32"),
        s.replace("count", "count junk"),
    ] {
        assert!(
            discover(&bad, DEFAULT_BUDGET).certificate.is_none(),
            "{bad}"
        );
    }
}

#[test]
fn roots_and_coefficients_must_be_exact() {
    for (rhs, n) in [("z^3", "4"), ("2*z^3", "1"), ("3*z^2", "2"), ("5*z", "3")] {
        let s = format!("Model natural x,y,z,t; x>0; y>0; x+y={rhs}; t>=x; t>=y; minimum t");
        let c = discover(&s, DEFAULT_BUDGET).certificate.unwrap();
        assert!(c.verify());
        assert!(matches!(c.answer,Answer::Extremum{ref value,..} if value==n));
    }
}

#[test]
#[cfg(target_pointer_width = "64")]
fn explicit_work_limits_reach_the_finite_search() {
    use nietslov::goal::MAX_EXTENDED_BUDGET;
    assert_eq!(MAX_EXTENDED_BUDGET, 100_000_000_000);
    // Stop safely at the first tuple when the entire product fits.
    let q = "Space a,b,c,d,e,f,g,h,j,k,l in 1..10; maximum (a+100)^32";
    let at = discover(q, MAX_EXTENDED_BUDGET);
    assert_eq!(at.work, 1);
    assert_eq!(at.reason.as_deref(), Some("integer evaluation limit"));
    let wider = q.replace("1..10", "1..11");
    for (problem, budget) in [(q, MAX_EXTENDED_BUDGET - 1), (&wider, usize::MAX)] {
        let d = discover(problem, budget);
        assert_eq!(d.work, 0);
        assert_eq!(d.reason.as_deref(), Some("finite product exceeds budget"));
    }
}
