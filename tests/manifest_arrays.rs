use nietslov::{execute, manifest::Manifest};
use serde_json::{json, Value};

fn check(m: Value, expected: &str) -> Value {
    let a = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
    let answer = &a["answer"];
    assert_eq!(
        answer.get("count").unwrap_or(&answer["value"]),
        expected,
        "{a}"
    );
    let cert = &a["certificate"];
    let valid = |q: &Value| {
        execute(&json!({"operation":"verify","manifest":q,"certificate":cert,"verifier":"native"}))
            .unwrap()["valid"]
            == true
    };
    assert!(valid(&m));
    assert!(!valid(&json!({"version":1,"statement":"Add another row."})));
    let input = Manifest::parse(&m.to_string()).unwrap();
    let work = a["work"].as_u64().unwrap() as usize;
    assert!(input.discover(work - 1).unwrap().certificate().is_none());
    if let Some(inferred) = a.get("inferred") {
        let direct = Manifest::parse(&inferred.to_string()).unwrap();
        assert_eq!(a["compiled"], direct.compile().unwrap());
    }
    a
}

#[test]
fn comparison_lines_keep_argument_order_and_ties() {
    for (rule, want) in [
        ("nondecreasing(b,a,2)", "3"),
        ("strictly_increasing(b,a,2)", "0"),
        ("strictly_decreasing(3,b,a)", "1"),
        ("nonincreasing(b,b,a)", "6"),
    ] {
        check(
            json!({"version":1,"unknowns":{"a":"1..3","b":"1..3"},"constraints":[rule],"goal":{"count":"all"}}),
            want,
        );
    }
    check(
        json!({"version":1,"unknowns":{"f":{"type":"function","from":"1..3","to":"1..4"}},"constraints":["strictly_increasing(f)"],"goal":{"count":"all"}}),
        "4",
    );
    check(
        json!({"version":1,"unknowns":{"nondecreasing":{"type":"function","from":"1..2","to":"1..3"}},"constraints":["nondecreasing(1)=2"],"goal":{"count":"all"}}),
        "3",
    );
}

#[test]
fn rows_and_columns_count_distinct_labeled_positions() {
    // Weakly increasing rows are forced to be constant by three
    // strictly increasing entries per column drawn from three symbols.
    check(
        json!({"version":1,"statement":"How many 3 by 3 arrays of symbols 0 through 2 have weakly increasing rows and strictly increasing columns?"}),
        "1",
    );
    check(
        json!({"version":1,"statement":"How many 2 by 3 arrays of symbols 1 through 3 have pairwise distinct entries in each row and strictly increasing entries in each column?"}),
        "0",
    );
    check(
        json!({"version":1,"statement":"How many 3 by 3 arrays of symbols -1 through 1 contain each symbol once per row and once per column?"}),
        "12",
    );
}

#[test]
fn named_cells_keep_the_shape_and_observation() {
    let ragged="Consider all left-justified arrays of row lengths 2,1 with rows (p,q),(r). Entries lie in {0,1,2}. Rows are weakly increasing and columns strictly increasing downwards.";
    check(
        json!({"version":1,"statement":format!("{ragged} How many such arrays are there?")}),
        "8",
    );
    check(
        json!({"version":1,"statement":format!("{ragged} Keep arrays with entry sum 3. Compute the sum of q+r over these arrays.")}),
        "6",
    );
    check(
        json!({"version":1,"statement":"Plane partitions in a 1 by 3 by 2 box have rows (s,t,u) of integers from 0 to 2, weakly decreasing rightwards and downwards. Among those of volume 3, find the mean of s-u with each plane partition equally likely."}),
        "1",
    );
    check(
        json!({"version":1,"statement":"Choose uniformly a strict-row monotone triangle with bottom row -2,3. Its remaining rows from bottom to top are p. Each entry is between the two entries below it, endpoints included. Determine the expectation of p."}),
        "1/2",
    );
}

#[test]
fn unsupported_shape_or_qualification_is_never_discarded() {
    for text in [
        "How many 2 by 3 arrays of symbols 1 through 3 have pairwise distinct rows and strictly increasing columns?",
        "How many 2 by 4 arrays of symbols 1 through 4 contain each symbol once per row and once per column?",
        "How many 3 by 3 arrays of symbols 1 through 3 contain each symbol once per row and once per column? Count up to permutation.",
        "How many 4000000000 by 4000000000 arrays of symbols 1 through 3 have weakly increasing rows and strictly increasing columns?",
        "Consider all left-justified arrays of row lengths 2,1 with rows (p,q),(q). Entries lie in {0,1,2}. Rows are weakly increasing and columns strictly increasing downwards. How many such arrays are there?",
        "Plane partitions in a 2 by 1 by 2 box have rows (s,t) of integers from 0 to 2, weakly decreasing rightwards and downwards. Among those of volume 3, find the mean of s-t.",
        "Choose uniformly a strict-row monotone triangle with bottom row 1,4,7. Its remaining rows from bottom to top are a<b. Each entry is between the two entries below it, endpoints included. Determine the expectation of a.",
    ] {
        let q=Manifest::Statement{version:1,statement:text.to_owned()};
        assert_eq!(q.compile().unwrap(),text);
    }
}
