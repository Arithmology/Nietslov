use nietslov::{
    api,
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean,
};

fn example() -> &'static str {
    api::specification("construct").unwrap()["balanced_draws_example"]["problem"]
        .as_str()
        .unwrap()
}

fn check(q: &str, expected: u128) {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    assert_eq!(c.problem, q);
    assert_eq!(
        c.answer,
        Answer::Count {
            count: expected.to_string()
        }
    );
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
}

#[test]
fn counts_position_bijections_and_rejects_tampering() {
    check(example(), 8);
    let mut c = discover(example(), DEFAULT_BUDGET).certificate.unwrap();
    for q in [
        example().replace(" & c+e+g=t", ""),
        example().replace("1..9", "[1,2,3,4,5,6,7,8,10]"),
        example().replace("1..9", "1..10"),
        example().replace("t=a+b+c", "t=a+b+b"),
        example().replace("a+e+j=t", "a+e+h=t"),
        example().replace("b+e+h=t", "b+e+h>=t"),
        example().replace("b+e+h=t", "b+e+h=t | a=b"),
        example().replace("draw ", "pick "),
        example().replace("; count", "; sum a"),
    ] {
        c.problem = q;
        assert!(!c.verify(), "{}", c.problem);
        assert!(c.lean_source().is_err());
    }
    c.problem = example().into();
    c.answer = Answer::Count { count: "9".into() };
    assert!(!c.verify());
}

#[test]
fn non_square_covers_and_repeated_values() {
    // All pairs must consist of complements. Their order and orientation are free.
    check("Space draw a,b,c,d,e,f,g,h,j,k from 1..10; let s=a+b; where s=c+d & e+f=s & g+h=s & j+k=s; count",120*32);
    let q="Space draw a,b,c,d,e,f,g,h,j from [-1,-1,-1,0,0,0,1,1,1]; let t=a+b+c; where d+e+f=t & g+h+j=t; count";
    check(q, 6u128.pow(6));
    check(
        &q.replace("[-1,-1,-1,0,0,0,1,1,1]", "[7,7,7,7,7,7,7,7,7]"),
        362880,
    );
    check(
        &q.replace("[-1,-1,-1,0,0,0,1,1,1]", "[1,2,3,4,5,6,7,8,10]"),
        0,
    );
}

#[test]
fn crossed_partitions_with_disjoint_transversals() {
    let q="Space draw a,b,c,d,e,f,g,h,j,k,l,m,n,o,p,q from 1..16; let z=a+b+c+d; where e+f+g+h=z & j+k+l+m=z & n+o+p+q=z & a+e+j+n=z & b+f+k+o=z & c+g+l+p=z & d+h+m+q=z & a+f+l+q=z & d+g+k+n=z; count";
    check(q, 7040);
    assert_eq!(
        discover(q, DEFAULT_BUDGET)
            .certificate
            .unwrap()
            .lean_source()
            .unwrap_err(),
        "Lean draw limit"
    );
}

#[test]
fn larger_budgets_are_explicit() {
    let q="Space draw a,b,c,d,e,f,g,h,j,k,l,m,n,o,p,q,r,s,t,u from 1..20; let z=a+b+c+d+e; where f+g+h+j+k=z & l+m+n+o+p=z & q+r+s+t+u=z; count";
    // A nonintegral total proves unsatisfiability before any search.
    check(q, 0);
    let q = q.replace(
        "1..20",
        "[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,22]",
    );
    let d = discover(&q, DEFAULT_BUDGET);
    assert_eq!(d.reason.as_deref(), Some("budget exhausted"));
    assert_eq!(d.work, DEFAULT_BUDGET);
    let full = discover(&q, 10_000_000);
    let c = full.certificate.unwrap();
    assert!(c.verify());
    assert_eq!(
        discover(&q, full.work).certificate.unwrap().answer,
        c.answer
    );
    assert!(discover(&q, full.work - 1).certificate.is_none());
}

#[test]
#[ignore = "requires Lean 4.37.1"]
fn independent_position_count() {
    let c = discover(example(), DEFAULT_BUDGET).certificate.unwrap();
    assert!(lean::verify_goal(&c).unwrap());
}
