use nietslov::{api, goal::draw_reduction};

fn example() -> &'static str {
    api::specification("draw_reduction").unwrap()["example"]["problem"]
        .as_str()
        .unwrap()
}

#[test]
fn reduction_binds_the_request_and_every_claim() {
    let q = example();
    let mut r = draw_reduction(q).unwrap();
    assert_eq!((r.total, r.candidates, r.multiplicity), (15, 8, 8));
    r.total += 1;
    assert!(!r.verify().unwrap());
    r.total -= 1;
    r.multiplicity *= 2;
    assert!(!r.verify().unwrap());
    r.multiplicity /= 2;
    r.candidates -= 1;
    assert!(!r.verify().unwrap());
    r.candidates += 1;
    r.problem = q.replace(" & c+e+g=t", "");
    assert!(!r.verify().unwrap());
    r.problem = q.into();
    r.source.push_str("invalid");
    assert!(!r.verify().unwrap());
}

#[test]
fn unsupported_draws_are_rejected() {
    for q in [
        example().replace("a+b+c", "a+b+b"),
        example().replace("1..9", "[1,2,3,4,5,6,7,8,10]"),
        example().replace("count", "sum a"),
        example().replace("draw", "other"),
        example().replace("a+d+g=t", "a+d+g>=t"),
    ] {
        assert!(draw_reduction(&q).is_err());
    }
}

#[test]
fn checked_scope_is_explicit() {
    let request = &api::specification("draw_reduction").unwrap()["example"];
    let result = nietslov::execute(request).unwrap();
    assert_eq!(result["problem"], example());
    for key in ["reduction_verified", "valid", "answer", "certificate"] {
        assert!(result.get(key).is_none());
    }
}

#[test]
#[ignore = "requires Lean 4.37.1"]
fn complete_subgroup_and_signed_total() {
    // All five blocks can be freely permuted. Fixing one leaves a subgroup
    // of order 24, whereas the first 32 permutations need not be closed.
    let q = "Space draw a,b,c,d,e,f,g,h,j,k from -10..-1; let t=a+b; where c+d=t & e+f=t & g+h=t & j+k=t; count";
    let r = draw_reduction(q).unwrap();
    assert_eq!((r.total, r.candidates, r.multiplicity), (-11, 5, 24));
    assert!(r.verify().unwrap());
}
