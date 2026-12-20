use nietslov::goal::{discover, Answer, DEFAULT_BUDGET};

fn check(p: &str, expected: usize) {
    let d = discover(p, DEFAULT_BUDGET);
    let mut c = d.certificate.expect("exact join");
    assert_eq!(
        c.answer,
        Answer::Count {
            count: expected.to_string()
        }
    );
    assert!(c.verify());
    c.answer = Answer::Count {
        count: (expected + 1).to_string(),
    };
    assert!(!c.verify());
}
#[test]
fn keep_all_positions_on_a_tie() {
    let xs = (-38i32..=38).collect::<Vec<_>>();
    let ys = [-1, -1, 0, 1, 1, 2, 2];
    let mut count = 0;
    for x in &xs {
        for y in &ys {
            for z in &xs {
                for w in &ys {
                    if x * x - 2 * y == z * z + 3 * w - 5 {
                        count += 1;
                    }
                }
            }
        }
    }
    for names in ["x,z", "z,x"] {
        check(&format!("Space {names} in -38..38; w,y in [-1,-1,0,1,1,2,2]; where x^2-2*y=z^2+3*w-5; count"),count);
    }
}
#[test]
fn gaps_empty_sums_and_free_axes() {
    for (q, n) in [
        ("x+y=z", 5050),
        ("x+y=z+300", 0),
        ("x-x=y-y", 1_000_000),
        ("x=z-2", 9800),
    ] {
        check(&format!("Space x,y,z in 0..99; where {q}; count"), n);
    }
}
#[test]
fn coupled_terms_and_extra_guards_are_never_discarded() {
    let d = discover("Space a,b,c in 0..69; where a*b=c & a<b; count", 1_000_000);
    let count = (0..70)
        .map(|a| (a + 1..70).filter(|b| a * b < 70).count())
        .sum::<usize>();
    assert_eq!(
        d.certificate.unwrap().answer,
        Answer::Count {
            count: count.to_string()
        }
    );
    let d = discover("Space a,b,c in 0..69; where a*b=c; count", 1_000_000);
    let count = (0..70)
        .map(|a| (0..70).filter(|b| a * b < 70).count())
        .sum::<usize>();
    assert_eq!(
        d.certificate.unwrap().answer,
        Answer::Count {
            count: count.to_string()
        }
    );
}
