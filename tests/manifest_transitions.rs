use nietslov::{
    goal::{Answer, DEFAULT_BUDGET},
    manifest::Manifest,
};
use serde_json::json;

fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn labeled_tables_preserve_the_original_question_and_work() {
    for (s, expected) in [
        ("How many transitive, irreflexive binary relations are there on a labeled four-element set?", "219"),
        ("How many binary operations on {7,-1} are associative? Keep all element labels and impose no identity or commutativity.", "8"),
        ("How many maps from the three-dimensional Boolean cube to {0,1} are nonincreasing in every coordinate, including both constant maps?", "20"),
        ("List all two-bit words once starting at 11. Consecutive words must differ in one bit, including the last and first. How many such lists are there? Reversing the traversal gives a different list.", "2"),
        ("A ring of 6 labeled binary sites updates synchronously. For left, center and right values x,i,j the next center value is x. How many starting patterns return after four steps, including shorter periods?", "4"),
        ("A ring of 5 labeled binary sites updates synchronously. For left, center and right values l,c,r the next center value is 1-c. How many starting patterns return after 1 step, including shorter periods?", "0"),
    ] {
        let m=statement(s);
        let d=m.discover(DEFAULT_BUDGET).unwrap();
        let c=d.certificate().expect(s);
        assert!(c.verify_against(&m,None).unwrap());
        assert!(!c.verify_against(&statement("Count a different family"),None).unwrap());
        assert!(matches!(&c.proof.answer,Answer::Count{count} if count==expected));
        let explicit=Manifest::from_value(&json!(d.inferred.unwrap())).unwrap().discover(DEFAULT_BUDGET).unwrap();
        assert_eq!(explicit.compiled,d.compiled);
        assert_eq!(explicit.result.work,d.result.work);
        assert!(m.discover(0).unwrap().certificate().is_none());
    }
}

#[test]
fn altered_alphabets_rules_and_quotients_fail_closed() {
    for s in [
        "How many transitive binary relations are there on a labeled four-element set?",
        "Count strict partial orders on an unlabeled 4-element set.",
        "How many associative binary operations on {1,2,1}?",
        "How many binary operations on {2,3,7} are associative? Require an identity.",
        "How many maps from the 64-dimensional Boolean cube to {0,1} are nondecreasing in every coordinate?",
        "List all two-bit words once starting at 12. Consecutive words must differ in one bit, including the last and first. How many such lists are there? Reversing the traversal gives a different list.",
        "List all two-bit words once starting at 10. Consecutive words must differ in one bit, including the last and first. How many such lists are there? Reversing the traversal gives the same list.",
        "A ring of 5 labeled binary sites updates synchronously. For left, center and right values a,b,c the next center value is a+b. How many starting patterns return after 2 steps, including shorter periods?",
        "A ring of 5 labeled binary sites updates synchronously. For left, center and right values a,b,a the next center value is a. How many starting patterns return after 2 steps, including shorter periods?",
        "A ring of 5 labeled binary sites updates synchronously. For left, center and right values a,b,c the next center value is b. How many starting patterns return after 2 steps, excluding shorter periods?",
    ] {
        assert_eq!(statement(s).compile().unwrap(), s);
    }
}
