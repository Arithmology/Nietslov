use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn the_same_matrix_has_different_observations() {
    let q = "Find the rank of [[2,4,0],[1,2,0],[0,0,3]]";
    let c = solved(q);
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(result["certificate"], json!(c));
    assert_eq!(
        result["answer"],
        json!({"kind":"rank","rank":2,"independent_rows":[0,2],"weights":[["1","0"],["1/2","0"],["0","1"]]})
    );
    let answer = |s: &str| json!(solved(&q.replace("rank", s)).answer);
    assert_eq!(
        answer("nullspace"),
        json!({"kind":"nullspace","basis":[["-2","1","0"]],"free_columns":[1]})
    );
    assert_eq!(answer("determinant")["value"], "0");
    // The top block has trace 4 and determinant 0. The third diagonal
    // entry contributes another 3 to the trace and its own eigenvalue.
    assert_eq!(answer("trace")["value"], "7");
    assert_eq!(
        answer("inverse"),
        json!({"kind":"singular","left_kernel":["-1/2","1","0"]})
    );
    assert_eq!(
        answer("eigenvalues")["roots"],
        json!([["0", 1], ["3", 1], ["4", 1]])
    );
}

#[test]
fn complete_representations_and_closed_entries() {
    let answer = |s: &str| json!(solved(s).answer);
    assert_eq!(answer("Compute rank([[0,0],[0,0]])")["rank"], 0);
    assert_eq!(
        answer("Evaluate nullspace([[1,0],[0,1]])")["basis"],
        json!([])
    );
    assert_eq!(
        answer("Find the inverse of [[1,2],[3,4]]")["entries"],
        json!([["-2", "1"], ["3/2", "-1/2"]])
    );
    assert_eq!(answer("Compute rank([[sqrt(4),4],[3,6]])")["rank"], 1);
    assert_eq!(
        answer("Find the eigenvalues of [[2,1],[0,2]]")["roots"],
        json!([["2", 2]])
    );
    assert_eq!(
        answer("Evaluate eigenvalues([[1/2,1],[0,-3/2]])")["roots"],
        json!([["-3/2", 1], ["1/2", 1]])
    );
    assert_eq!(
        answer("Compute eigenvalues([[1,0,0,0],[0,2,0,0],[0,0,3,0],[0,0,0,4]])")["roots"],
        json!([["1", 1], ["2", 1], ["3", 1], ["4", 1]])
    );
    assert_eq!(
        answer("Evaluate charpoly([[2,1],[0,2]])")["terms"],
        json!([[[0], "4"], [[1], "-4"], [[2], "1"]])
    );
}

#[test]
fn symbolic_entries_flow_through_existing_representations() {
    let answer = |s: &str| json!(solved(s).answer);
    assert_eq!(
        answer("Determine det([[u,v],[1,1]]) given u-v=11")["value"],
        "11"
    );
    assert_eq!(
        answer("Solve det([[x,3],[3,x]])=0")["roots"],
        json!([["-3", 1], ["3", 1]])
    );
    assert_eq!(answer("Count det([[x,2],[3,y]])=0 over 0..6")["count"], "4");
    assert_eq!(
        answer("Differentiate det([[x,3],[1,x]]) at x=4")["value"],
        "8"
    );
    assert_eq!(
        answer("Let f(t)=det([[t,2],[1,t]]). Compute f(5)")["value"],
        "23"
    );
    assert_eq!(
        answer(r"Evaluate $\det\begin{pmatrix} 3 & 4 \\ 2 & 5 \end{pmatrix}$")["value"],
        "7"
    );
}

#[test]
fn four_by_four_vandermonde_including_repeated_nodes() {
    for a in -3i64..=3 {
        for b in -3i64..=3 {
            let nodes = [a, b, -1, 2];
            let rows = nodes.map(|x| [1, x, x * x, x * x * x]);
            let mut product = 1;
            for (i, x) in nodes.iter().enumerate() {
                for y in &nodes[..i] {
                    product *= x - y;
                }
            }
            let request = format!("Evaluate det({rows:?})");
            assert_eq!(json!(solved(&request).answer)["value"], product.to_string());
        }
    }
}

#[test]
fn no_partial_spectra_or_dropped_qualifications() {
    for q in [
        "Find the eigenvalues of [[1,0,0],[0,0,-1],[0,1,0]]",
        "Find the inverse of [[1,2,3],[4,5,6]]",
        "Find the trace of [[1,2]]",
        "Find the rank of [[1],[2,3]]",
        "Compute rank([[]])",
        "Evaluate rank([])",
        "Compute nullspace([[x,1]])",
        "Evaluate det([[1,2],[3]])",
        "Compute trace([[1,1/0],[4,3]])",
        "Compute det([[1,0],[1/0,3]])",
        "Find the inverse of [[2]] by row reduction",
        "Compute rank([[2]]) over GF(2)",
        "Compute eigenvalues([[t,2],[3,4]])",
        "Evaluate inverse([[2]]) and explain",
        r"Evaluate $\det\begin{pmatrix} 3 & 4 \\ 2 & 5 \end{bmatrix}$",
        "Find the determinant of [[0,0,0,0,0],[0,0,0,0,0],[0,0,0,0,0],[0,0,0,0,0],[0,0,0,0,0]]",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn altered_witnesses_are_rejected() {
    for (q, field) in [
        ("Compute rank([[0,1],[0,2]])", "weights"),
        ("Compute inverse([[0,1],[0,2]])", "left_kernel"),
        ("Compute inverse([[0,1],[2,2]])", "entries"),
        ("Compute nullspace([[0,1],[0,2]])", "basis"),
        ("Compute eigenvalues([[0,1],[0,2]])", "roots"),
    ] {
        let mut v = json!(solved(q));
        v["answer"][field] = json!([]);
        let fake: Certificate = serde_json::from_value(v).unwrap();
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_the_entire_span_and_inverse() {
    for q in [
        "Find the rank of [[2,4,0],[1,2,0],[0,0,3]]",
        "Find the nullspace of [[1,2,3],[0,1,1]]",
        "Compute rank([[sqrt(4),4],[3,6]])",
        "Compute inverse([[1,2],[3,4]])",
        "Compute inverse([[0,1],[0,2]])",
        "Find the eigenvalues of [[2,1],[0,2]]",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap(), "{q}");
    }
}
