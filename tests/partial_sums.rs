use nietslov::{
    api,
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean,
};

#[test]
fn the_count_is_bound_to_the_complete_input_and_budget() {
    let spec = api::specification("construct").unwrap();
    let q = spec["partial_sums_example"]["problem"].as_str().unwrap();
    let d = discover(q, DEFAULT_BUDGET);
    let mut c = d.certificate.unwrap();
    assert_eq!(c.problem, q);
    assert_eq!(
        c.answer,
        Answer::Count {
            count: "792".into()
        }
    );
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    for problem in [
        q.replace("=5", "=6"),
        q.replace("=5", "=5 & a=0"),
        q.replace("0..1", "[0,0,1]"),
        q.replace("a+b", "a+a"),
        q.replace("a+b", "a+unknown"),
        q.replace("a+b", "a*b"),
        q.replace("=5", "=5 | a=0"),
        q.replace("a,b", "a,a"),
        q.replace("Space ", "Space draw ").replace(" in ", " from "),
        q.replace("count", "probability a=1"),
    ] {
        c.problem = problem;
        assert!(!c.verify(), "{}", c.problem);
        assert!(c.lean_source().is_err());
    }
    c.problem = q.into();
    c.answer = Answer::Count {
        count: "793".into(),
    };
    assert!(!c.verify());
}

#[test]
fn compare_overlapping_filters_with_all_assignments() {
    // All 512 assignments for each pair of bounds. A prefix is shared
    // and later discarded while another one survives a block boundary.
    for lo in 0..=5 {
        for hi in 0..=5 {
            let q=format!("Space a,b,c,d,e,f,g,h,j in 0..1; where j+c+a+f+b>={lo} & a+b+e+g+h<={hi}; where d+h=1; count");
            let expected = (0..512u32)
                .filter(|v| {
                    (v & 0b100100111).count_ones() >= lo
                        && (v & 0b011010011).count_ones() <= hi
                        && (v & 0b010001000).count_ones() == 1
                })
                .count();
            let c = discover(&q, DEFAULT_BUDGET).certificate.unwrap();
            assert_eq!(
                c.answer,
                Answer::Count {
                    count: expected.to_string()
                },
                "{q}"
            );
            assert!(c.verify());
        }
    }
}

#[test]
fn limits_do_not_truncate_a_space_or_a_condition() {
    let names = |n: usize| {
        (0..n)
            .map(|i| format!("x{i}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    for p in [
        format!("Space {} in 0..1; where x0=0; count", names(129)),
        format!(
            "Space {} in 0..1; where {}; count",
            names(10),
            vec!["x0=0"; 513].join(" & ")
        ),
        format!(
            "Space {} in 0..1; where x0=1{}; count",
            names(10),
            " ".repeat(16384)
        ),
    ] {
        assert!(discover(&p, DEFAULT_BUDGET).certificate.is_none());
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn replay_signed_positions_and_multiplicity() {
    let q =
        "Space a,b,c,d,e in [-1,0,0,1]; f,g,h,j in 0..1; where a+b+c+d+e=0 & a+d+f+g+h+j>=2; count";
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(lean::verify_goal(&c).unwrap());
    assert!(c.lean_source().unwrap().contains("by decide +kernel"));
}
