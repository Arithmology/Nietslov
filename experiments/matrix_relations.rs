//! Independent checks for rank, trace images and matrix words.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 1i64..=6 {
        let v = |x: i64| json!(x.to_string());
        // Row two is twice row one. For the diagonal matrix the
        // discarded singular values are k,k+1,k+2.
        cases.push((format!("A real 2 by 3 matrix has rows (1,{k},a), (2,b,{}). Every 2 by 2 minor is zero. Find a+b.",6*k),v(5*k)));
        let rows = (0..5)
            .map(|i| {
                let row = (0..5)
                    .map(|j| if i == j { k + 4 - i } else { 0 })
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>();
                format!("({})", row.join(","))
            })
            .collect::<Vec<_>>()
            .join(", ");
        cases.push((format!("Let G have rows {rows}. For real matrices U of size 5 by 2 and V of size 2 by 5, find the minimum squared Frobenius distance from UV to G?"),v((0..3).map(|i|(k+i)*(k+i)).sum())));
        // X and Y are off-diagonal. Exactly one diagonal entry of XY
        // is nonzero and the two choices both occur.
        cases.push((format!("J=diag({k},-{k}). Real 2 by 2 matrices X,Y are traceless and satisfy det X=-1, det Y=0, tr(JX)=0, tr(JY)=0, tr(XY)=3. Find the complete set of values of tr(JXY)."),json!([(-3*k).to_string(),(3*k).to_string()])));
        // D and M are conjugate by DM. The lower-left equation then
        // gives k*M21=-1. D^k has upper-right entry k².
        cases.push((format!("Let D=[[1,{k}],[0,1]] and let M be a real 2 by 2 matrix of determinant 1 with nonzero lower-left entry. Suppose DMD=MDM. Find tr(D^{k} M)."),v(2-k)));
        // The traces force c=k and b=0. Associativity forces a=0.
        // Multiplication on the ideal spanned by t contributes k,
        // and its determinant on the two-dimensional quotient is -k².
        cases.push((format!("A unital commutative associative real algebra has basis (1,s,t). The products satisfy s^2={}, st=a+bs+ct, t^2=0. Multiplication by s has trace {k} and multiplication by t has trace 0. Determine the determinant of multiplication by s-{k}t.",k*k),v(-k*k*k)));
    }
    super::inferred_declarations::compare(cases)
}
