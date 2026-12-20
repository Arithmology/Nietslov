//! Do trace, determinant and norm observations survive translation?
use crate::{Rational, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 2_i64..=6 {
        let (a, b) = (n, n + 1);
        let (t, q) = (a + b, a * b);
        // Diagonal spectra (n,1,-1), (a,b) and (1,2) give independent
        // controls. The solver receives no eigenvalues or coordinates.
        let power = |k: i64| n.pow(k as u32) + 1 + (-1_i64).pow(k as u32);
        for (text,value) in [
            (format!("A real 3 by 3 matrix T has trace {n}, trace of T^2 equal to {} and determinant {}. Compute the trace of T^{}.",n*n+2,-n,n+1),power(n+1)),
            (format!("A real 3 by 3 matrix N has trace {n}, trace of N^2 equal to {}, and trace of N^3 equal to {}. Determine the trace of N^{}.",n*n+2,n.pow(3),n+2),power(n+2)),
            (format!("A real 2 by 2 matrix L has det(L)={q} and det(L+I)={}. Determine det(L^2+{n}I), where I is the identity.",q+t+1),(a*a+n)*(b*b+n)),
            (format!("The real matrix R=[[u,0],[0,w]] has trace {t} and determinant {q}. Compute the trace of R^3."),a.pow(3)+b.pow(3)),
            (format!("Real 2 by 2 matrices C,D satisfy tr C={t}, det C={q}, tr D=3, det D=2, tr(CD)={}. Find det(CD-2DC+3C-D).",a+2*b),(2*a-1)*(b-2)),
            (format!("For real 2 by 2 matrices C,D, tr(C)={t}, det(C)={q}, tr(D)=3, det(D)=2 and tr((C+D)^2)={}. Determine det(C^2+D).",(a+1).pow(2)+(b+2).pow(2)),(a*a+1)*(b*b+2)),
        ]{cases.push((text,json!(value.to_string())))}
        // One eigenvalue proportional to n-1 and n-1 proportional to -1.
        let moment = Rational::new((n - 2).pow(2).into(), (n * (n - 1)).into());
        cases.push((format!("A real symmetric {n} by {n} matrix R has trace zero and squared Frobenius norm one. Find the maximum of (tr(R^3))^2."),json!(moment.to_string())));
        {
            // The opposed elementary matrices E12 and E21 attain 2.
            cases.push((format!("For arbitrary real {n} by {n} matrices L and R of Frobenius norm 1 each, what is the maximum squared Frobenius norm of LR-RL?"),json!("2")));
        }
        if n <= 4 {
            // Exhaust all binary matrices up through order four.
            let k = n as usize;
            let peak = (0..1u32 << (k * k))
                .map(|bits| det(bits, k, 0, (1 << k) - 1))
                .max()
                .unwrap();
            cases.push((format!("Find the maximum determinant of a {n} by {n} matrix with entries either 0 or 1."),json!(peak.to_string())));
        }
    }
    for k in 2..=4 {
        let symbols = (1..=k)
            .map(|i| format!("T_{i}"))
            .collect::<Vec<_>>()
            .join(",");
        let side = if k == 2 { 3 } else { 2 };
        let text=format!("Let {symbols} be real symmetric {side} by {side} matrices with total squared Frobenius norm 2. Determine the maximum of the sum over p<q of the squared Frobenius norms of T_q T_p - T_p T_q.");
        // Rotate a pair of traceless symmetric blocks so all eight entries are ±1/2.
        cases.push((text, json!("2")));
    }
    super::inferred_declarations::compare(cases)
}

fn det(bits: u32, n: usize, row: usize, cols: usize) -> i32 {
    if cols == 0 {
        return 1;
    }
    let mut sign = 1;
    let mut sum = 0;
    for j in 0..n {
        if cols & (1 << j) != 0 {
            if bits & (1 << (n * row + j)) != 0 {
                sum += sign * det(bits, n, row + 1, cols ^ (1 << j));
            }
            sign = -sign;
        }
    }
    sum
}
