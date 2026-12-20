use nietslov::goal::{discover, discover_with_resources, Answer, Resources, DEFAULT_BUDGET};

fn problem(n: usize) -> String {
    let names = (0..n * (n - 1))
        .map(|i| format!("b{i}"))
        .collect::<Vec<_>>();
    let arc = |i: usize, j: usize| &names[i * (n - 1) + j - usize::from(j > i)];
    let mut clauses = vec![];
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            if i < j {
                clauses.push(format!("0={}*{}", arc(j, i), arc(i, j)));
            }
            for k in 0..n {
                if i != k && j != k {
                    clauses.push(format!("1+{}>={}+{}", arc(i, k), arc(j, k), arc(i, j)));
                }
            }
        }
    }
    clauses.reverse();
    format!(
        "Space {} in 0..1; where {}; count",
        names.join(","),
        clauses.join(" & ")
    )
}

#[test]
fn all_three_transitive_conclusions_are_needed() {
    let p = problem(6);
    let mut c = discover(&p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Count{count} if count=="130023"));
    let clause = "1+b1>=b6+b0";
    assert!(p.contains(clause));
    for q in [
        p.replace(clause, "1+b1>=b6+b5"),
        p.replace(clause, "1+b0>=b11+b1"),
        p.replace(clause, "1+b1>=b6+b1"),
        p.replace("0=b5*b0", "0=b6*b0"),
    ] {
        c.problem = q;
        assert_ne!(c.verify_with_resources(Resources::default()), Ok(true));
    }
}

#[test]
fn working_tables_and_interruption_are_checked_on_replay() {
    let p = problem(7);
    let d = discover(&p, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    for b in [
        Resources::with_work(d.work - 1),
        Resources {
            table_bytes: 32,
            ..Resources::default()
        },
    ] {
        assert!(discover_with_resources(&p, b).certificate.is_none());
        assert!(c.verify_with_resources(b).is_err());
    }
}
