use nietslov::{execute, goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn sampling_order_and_filters_survive_replay() {
    let cases = [
        ("How many 2-element subsets of {3,6,9,12} sum to 15?", Some("pick"), "2"),
        ("How many two-element subsets of {3,4,…,7} sum to 9 and contain no two consecutive integers?",Some("pick"),"1"),
        ("Two labeled registers each contain an integer from 3 through 7. The entries are distinct and sum to 9. How many register settings are possible?",None,"4"),
        ("Draw two integers uniformly with replacement from 2 through 4. What is the probability that their values are distinct?",None,"2/3"),
        ("Draw two integers uniformly without replacement from 2 through 4. What is the probability that their values are distinct?",Some("draw"),"1"),
        ("Two independent fair three-sided dice are labeled 2 through 4. Given that their sum is odd, what is the expected smallest roll?",None,"5/2"),
        ("Two fair three-sided dice are independent. Given that their values are distinct and sum to 4, what is the expected largest value?",None,"3"),
        ("How many binary strings of length 4 have no consecutive ones?", None, "8"),
        ("How many labeled circular binary strings of length 4 have no consecutive ones?", None, "7"),
        ("Five independent fair coin flips have at least one tail and no consecutive tails. Conditional on these facts, what is the expected number of heads?", None, "10/3"),
        ("Four independent fair bits. What is the probability of exactly 3 changes between adjacent positions?", None, "1/8"),
        ("Place six independent fair bits at labeled positions around a circle. Condition on at least 2 zeros and no four consecutive zeros, including across the join. What is the expected number of edges joining different bits?", None, "39/11"),
    ];
    for (text, law, expected) in cases {
        let m = statement(text);
        let d = m.discover(DEFAULT_BUDGET).unwrap();
        let declaration = d.inferred.clone().expect(text);
        assert_eq!(json!(declaration)["unknowns"]["x"]["sampling"], json!(law));
        let direct = Manifest::Declared(Box::new(declaration))
            .discover(DEFAULT_BUDGET)
            .unwrap();
        assert_eq!(d.compiled, direct.compiled);
        assert_eq!(d.result.work, direct.result.work);
        let c = d.certificate().expect(text);
        assert!(c.verify_against(&m, None).unwrap());
        assert!(!c
            .verify_against(&statement(&format!("{text} Ignore odd values.")), None)
            .unwrap());
        let reply = execute(&json!({"operation":"manifest","manifest":m})).unwrap();
        assert_eq!(reply["inferred"], json!(d.inferred));
        let answer = &reply["answer"];
        assert_eq!(
            answer.get("count").unwrap_or(&answer["value"]),
            expected,
            "{text}"
        );
        assert!(m.discover(0).unwrap().certificate().is_none());
    }
}

#[test]
fn unsupported_clauses_leave_the_entire_question_untouched() {
    let cases = [
        "How many 3-element subsets of {1,3,...,9} sum to 12?",
        "How many 2-element subsets of {1,2,2,4} sum to 3?",
        "How many 4-element subsets of {1,...,12} have an even sum or contain 11?",
        "Two independent fair four-sided dice are labeled 0 through 4. What is the expected largest roll?",
        "Two fair four-sided dice are dependent. What is the expected largest roll?",
        "Draw two integers from 1 through 5. What is the expected largest value?",
        "Draw two integers uniformly with replacement from 1 through 5. Given that their sum is odd and prime, what is the expected largest value?",
        "Draw two integers uniformly without replacement from 1 through 5. What is the expected smallest value? Exclude pairs with 4.",
        "How many 999999999999999999999-element subsets of {1,...,8} sum to 16?",
        "How many circular binary strings of length 6 have no consecutive ones?",
        "How many binary strings of length 6 have no consecutive ones, including across the join?",
        "How many binary strings of length 6 have no zero consecutive zeros?",
        "Four pairwise independent fair bits. What is the expected number of ones?",
        "Four independent fair bits. Condition on exactly 2 tails. What is the expected number of ones?",
        "Four independent fair coin flips. Condition on no consecutive tails or exactly 2 heads. What is the expected number of heads?",
        "Place 5 independent fair bits at labeled positions around a circle. What is the expected number of changes between adjacent positions? Ignore the last edge.",
    ];
    for text in cases {
        let m = statement(text);
        assert_eq!(m.compile().unwrap(), text);
        assert!(m.discover(DEFAULT_BUDGET).unwrap().inferred.is_none());
    }
}

#[test]
fn an_impossible_condition_has_no_mean() {
    // Every change of bit on a circle must be undone before returning.
    let m = statement("Place five independent fair bits at labeled positions around a circle. Condition on exactly 3 changes between adjacent positions. What is the expected number of zeros?");
    let d = m.discover(DEFAULT_BUDGET).unwrap();
    assert!(d.inferred.is_some());
    assert!(d.certificate().is_none());
}
