//! Which facts about a matrix follow from the same coordinates?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Int, Rational as Q, Result,
};
use serde_json::{json, Value};

fn control(a: i32, b: i32, c: i32, d: i32) -> Result<()> {
    // Independent two-by-two formulas. No control values enter discovery.
    let det = a * d - b * c;
    let rank = if det != 0 {
        2
    } else {
        usize::from([a, b, c, d] != [0; 4])
    };
    let read = |op: &str| -> Result<Answer> {
        let q = format!("Evaluate {op}([[{a},{b}],[{c},{d}]])");
        let proof = discover(&q, DEFAULT_BUDGET)
            .certificate
            .ok_or("missing matrix answer")?;
        if !proof.verify() {
            return Err("invalid control certificate".into());
        }
        Ok(proof.answer)
    };
    if !matches!(read("det")?, Answer::Value{value} if value==det.to_string())
        || !matches!(read("rank")?, Answer::Rank{rank:r,..} if r==rank)
        || !matches!(read("nullspace")?, Answer::Nullspace{basis,..} if basis.len()+rank==2)
    {
        return Err("dimension or determinant mismatch".into());
    }
    match read("inverse")? {
        Answer::Singular { .. } if det == 0 => {}
        Answer::Inverse { entries } if det != 0 => {
            let scale = |x: i32| Q::new(Int::from(x), det.into()).to_string();
            if entries != [vec![scale(d), scale(-b)], vec![scale(-c), scale(a)]] {
                return Err("cofactor inverse disagreed".into());
            }
        }
        _ => return Err("wrong singularity decision".into()),
    }
    Ok(())
}

pub fn study() -> Result<Value> {
    let inputs = [
        "Find rank([[2,4,0],[1,2,0],[0,0,3]])",
        "Compute rank([[0,0],[0,0]])",
        "Find rank([[3,1],[9,3],[2,2],[4,2]])",
        "Evaluate rank([[1/2,1/3,1/4],[1,2/3,1/2]])",
        "Find inverse([[1,2],[3,4]])",
        "Compute inverse([[0,1,2],[2,1,0],[0,0,1]])",
        "Find inverse([[2,-1],[-4,2]])",
        "Find inverse([[0]])",
        "Find nullspace([[1,2,3],[0,1,1]])",
        "Find nullspace([[1,2,3],[3,6,9]])",
        "Evaluate nullspace([[1,0],[0,1]])",
        "Compute nullspace([[0,0,0]])",
        "Find det([[2,-1,0],[0,3,7],[1,1,1]])",
        "Compute det([[4/3,1],[2,3/2]])",
        "Find trace([[1,3],[4,8]])",
        "Solve det([[x,3],[3,x]])=0",
        "Determine det([[u,v],[1,1]]) given u-v=11",
        "Expand det([[a,b],[c,d]])",
        "Count det([[x,2],[3,y]])=0 over 0..6",
        "Evaluate $\\det\\begin{pmatrix} 3 & 4 \\\\ 2 & 5 \\end{pmatrix}$",
        "Evaluate rank([[2,4],[-1,-2]])",
        "Let f(t)=det([[t,2],[1,t]]). Compute f(5)",
        "Differentiate det([[x,3],[1,x]]) at x=4",
        "Compute trace([[1,1/0],[4,3]])",
        "Find the inverse of [[1,2,3],[2,3,4]]",
        "Find the rank of [[1,2],[3]]",
        "Compute det([[1,2,3],[4,5,6]])",
        "Compute nullspace([[a,b],[c,d]])",
        "Find the rank of [[1,2],[3,4]] over GF(2)",
        "Find the inverse of [[2]] by row reduction",
        "Find charpoly([[2,1],[0,2]])",
        "Find eigenvalues([[2,1],[0,2]])",
        "Find eigenvalues([[0,2],[2,0]])",
        "Compute eigenvalues([[1/2,1],[0,-3/2]])",
        "Find eigenvalues([[3,0,1],[0,4,0],[0,0,5]])",
        "Find eigenvalues([[4]])",
        "Find eigenvalues([[0,-1],[1,0]])",
        "Find eigenvalues([[1,0,0],[0,0,-1],[0,1,0]])",
        "Compute eigenvalues([[x,0],[0,1]])",
        "Find the characteristic polynomial of [[1,2,3],[2,3,4]]",
    ];
    let mut cases = Vec::new();
    for problem in inputs {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            if c.problem != problem || !c.verify() || !lean::verify_goal(c)? {
                return Err(format!("unverified matrix answer for {problem}"));
            }
        }
        cases.push(json!({"problem":problem,"certificate":d.certificate,"work":d.work,"trials":d.trials,"root_search":d.root_search,"reason":d.reason}));
    }

    let mut generated = 0;
    for a in -1..=1 {
        for b in -1..=1 {
            for c in -1..=1 {
                for d in -1..=1 {
                    control(a, b, c, d)?;
                    generated += 4;
                }
            }
        }
    }
    let batch = || {
        Ok(inputs
            .iter()
            .map(|q| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":generated,"search":sample(5,batch)?}))
}
