use nietslov::{goal::DEFAULT_BUDGET, manifest::Manifest};
use serde_json::json;
fn statement(s: &str) -> Manifest {
    Manifest::Statement {
        version: 1,
        statement: s.into(),
    }
}

#[test]
fn periodic_ties_count_once() {
    let s="Four beads carry labels 0,1 summing to 2. The sum of squared label differences over the four adjacent pairs, including the wraparound pair, is at most 4. Identify configurations under all rotations and reflections. How many different bracelets remain?";
    let m = statement(s);
    let r = m.discover(DEFAULT_BUDGET).unwrap();
    let mut c = r.certificate().unwrap();
    assert_eq!(json!(c.proof.answer)["count"], "2");
    assert!(c.verify_against(&m, None).unwrap());
    assert_eq!(
        Manifest::Declared(Box::new(r.inferred.unwrap()))
            .compile()
            .unwrap(),
        r.compiled
    );
    assert!(m.discover(0).unwrap().certificate().is_none());
    c.manifest = statement(&s.replace("most 4", "most 2"));
    assert!(!c.verify_against(&c.manifest, None).unwrap());
    for x in [
        s.replace(" and reflections", ""),
        s.replace("four adjacent", "five adjacent"),
        s.replace("including", "excluding"),
        s.replace("0,1", "1,1"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
#[test]
fn prefixes_need_every_up_step() {
    let s="Consider paths of 8 steps, each +1 or -1, starting and ending at height zero and never going below zero. Number steps from 1. Write p<q<r<s for the up-step positions. Keep paths with p+q+r+s congruent to 0 modulo 3 and r-p>=2. Determine the sum of qs over the remaining paths.";
    let p = statement(s).compile().unwrap();
    assert!(p.contains("pick ") && p.contains("v0<=1") && p.contains("v3<=7"));
    for x in [
        s.replace("8 steps", "7 steps"),
        s.replace("p<q", "p<=q"),
        s.replace("modulo 3", "modulo 0"),
        s.replace("up-step", "down-step"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
#[test]
fn counts_and_labels_must_agree() {
    let s="On a regular 8-gon numbered 0 through 7, choose two other vertices r<s in addition to vertex 0. Require that the three pairwise shorter arc lengths in edge units for the three vertices are all distinct. What is the sum of r+s over all such pairs? Keep labeled configurations distinct.";
    assert!(statement(s).compile().unwrap().contains("min("));
    for x in [
        s.replace("through 7", "through 8"),
        s.replace("r<s", "r<r"),
        s.replace("three pairwise", "four pairwise"),
        s.replace("labeled", "unlabeled"),
    ] {
        assert_eq!(statement(&x).compile().unwrap(), x);
    }
}
