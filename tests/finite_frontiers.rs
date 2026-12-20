use nietslov::goal::{discover, discover_with_resources, Answer, Resources, DEFAULT_BUDGET};

const RING:&str="Space a,b,c,d,e,f,g,h,j,k,l,m,n,o,p,q in 0..1; where a*b=b & a=q*a & b*c=c & d=c*d & e=d*e & f=e*f & f*g=g & g*h=h & j=h*j & j*k=k & k*l=l & m=l*m & m*n=n & o=n*o & o*p=p & p*q=q; count";

fn answer(problem: &str) -> String {
    let result = discover(problem, DEFAULT_BUDGET);
    let mut c = result
        .certificate
        .unwrap_or_else(|| panic!("{:?}", result.reason));
    assert!(c.verify());
    let (Answer::Value { value } | Answer::Count { count: value }) = &mut c.answer else {
        panic!()
    };
    let answer = std::mem::replace(value, "-973".to_owned());
    assert!(!c.verify());
    answer
}

#[test]
fn keep_all_variables_that_change_a_later_predicate() {
    assert_eq!(answer(RING), "2");
    assert_eq!(answer(&RING.replace("a=q*a", "a=1-q*a")), "15");
    assert_eq!(answer(&RING.replace("a=q*a", "a=1-q*a & a=0")), "0");
    assert_eq!(
        answer(&RING.replace("; count", "; expectation 2*(a-b)+q-5")),
        "-9/2"
    );
    assert_eq!(answer(&RING.replace("; count", "; sum a*q-b-5")), "-10");
    assert_eq!(
        answer(&RING.replace("; count", "; probability a+q>1 & b=p")),
        "1/2"
    );
}

#[test]
fn preserve_multiplicity_and_normalize_after_conditioning() {
    let head="Space x in [-2,-2,3]; a,b,c,d,e,f,g,h,j,k,l,m,n,o in 0..1; let t=max(0,x^2-5); where x+a<4";
    for (query, expected) in [
        ("count", "40960"),
        ("probability t>0", "1/5"),
        ("expectation x", "-1"),
        ("sum a", "16384"),
        ("minimum x-3*a", "-5"),
        ("maximum x+3*a", "3"),
    ] {
        assert_eq!(answer(&format!("{head}; {query}")), expected);
    }
    let impossible = head.replace("x+a<4", "x+a>8");
    assert_eq!(answer(&format!("{impossible}; count")), "0");
    assert_eq!(answer(&format!("{impossible}; sum t")), "0");
    for q in ["probability t>0", "expectation x", "minimum a", "maximum x"] {
        assert_eq!(
            discover(&format!("{impossible}; {q}"), DEFAULT_BUDGET)
                .reason
                .as_deref(),
            Some("empty conditioning space")
        );
    }
}

#[test]
fn replay_charges_both_live_tables_and_transitions() {
    let d = discover_with_resources(RING, Resources::default());
    let c = d.certificate.unwrap();
    let peak = d.resources.unwrap().peak_table_bytes;
    assert!(peak > 0 && d.work < DEFAULT_BUDGET);
    let budget = Resources {
        table_bytes: peak,
        work: d.work,
        workers: None,
    };
    assert!(c.verify_with_resources(budget).unwrap());
    for short in [
        Resources {
            table_bytes: peak - 1,
            ..budget
        },
        Resources {
            work: d.work - 1,
            ..budget
        },
    ] {
        let r = discover_with_resources(RING, short);
        assert!(r.certificate.is_none());
        assert!(c.verify_with_resources(short).is_err());
    }
}

#[test]
fn refuse_unrepresented_guards_and_incomplete_domains() {
    for s in [
        RING.replace("q*a", "a | q=1"),
        RING.replace("p*q", "missing"),
        RING.replace("0..1", "[]"),
        RING.replace("count", "probability 1=1 & o<"),
        RING.replace("a=q*a", "a=q*a & p=1=1"),
    ] {
        assert!(discover(&s, DEFAULT_BUDGET).certificate.is_none(), "{s}");
    }
}

#[test]
fn equality_unions_count_a_repeated_success_only_once() {
    let p = "Space x,y in 0..2; let t=max(x,y); where (x=2 | y=2 | x=2) & t>0";
    assert_eq!(answer(&format!("{p}; expectation t")), "2");
    assert_eq!(answer(&format!("{p}; probability x=y")), "1/5");
    assert_eq!(answer(&format!("{p}; count")), "5");
    assert_eq!(
        answer("Space x,y in 0..2; let t=max(x,y); expectation t"),
        "13/9"
    );
}

#[test]
fn signed_balances_survive_a_change_of_order() {
    for axes in ["a,b,c,d,e,f,g,h", "a,c,e,g,b,d,f,h"] {
        let q = format!(
            "Space {axes} in 0..1; u,v,w in 1..7; where (1-a)+b=c+d & e+f=g+h & u+v=w; count"
        );
        assert_eq!(answer(&q), (6 * 6 * 21).to_string());
    }
}

#[test]
fn choose_the_representation_before_allocating_a_wide_table() {
    let head = "Space a,b,c,d,e,f,g in 0..1";
    let p = "(1+a)*(1+b)*(1+c)*(1+d)*(1+e)*(1+f)*(1+g)";
    let small = format!("{head}; sum (1+a)*(1+b)*(1+c)*(1+d)*(1+e)*(1+f)");
    assert!(discover(&small, DEFAULT_BUDGET).factorization.is_none());
    assert_eq!(answer(&small), "1458");
    let wide = format!("{head}; sum {p}");
    assert!(discover(&wide, DEFAULT_BUDGET).factorization.is_some());
    assert_eq!(answer(&wide), "2187");
    assert_eq!(answer(&format!("{head}; sum max(0,{p})")), "2187");
    assert_eq!(answer(&format!("{head}; probability {p}=4")), "21/128");
    assert_eq!(answer(&format!("{head}; let h={p}; where h=4; sum a")), "6");
    assert!(discover(&format!("{head}; sum 1/({p}-1)"), DEFAULT_BUDGET)
        .certificate
        .is_none());
}
