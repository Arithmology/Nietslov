//! Can equal remaining constraints replace a list of individual assignments?
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    let names = |n: usize| (0..n).map(|i| format!("u{i}")).collect::<Vec<_>>();
    let walks = names(10);
    let mut positive = (1..walks.len())
        .map(|i| format!("{}>=0", walks[..i].join("+")))
        .collect::<Vec<_>>();
    positive.push(format!("{}=0", walks.join("+")));
    let cells = names(25);
    let lines = (0..5)
        .flat_map(|i| {
            [
                cells[i * 5..i * 5 + 5].join("+"),
                (0..5)
                    .map(|j| cells[5 * j + i].clone())
                    .collect::<Vec<_>>()
                    .join("+"),
            ]
        })
        .map(|s| format!("{s}=1"))
        .collect::<Vec<_>>();
    let cases = [
        // Binomial coefficient, Catalan number, permutation count.
        (
            "Space a,b,c,d,e,f,g,h,j,k,l,m in 0..1; where a+b+c+d+e+f+g+h+j+k+l+m=5; count"
                .to_string(),
            792u128,
        ),
        (
            format!(
                "Space {} in [-1,1]; where {}; count",
                walks.join(","),
                positive.join(" & ")
            ),
            42,
        ),
        (
            format!(
                "Space {} in 0..1; where {}; count",
                cells.join(","),
                lines.join(" & ")
            ),
            120,
        ),
        // Sum of the cubes of the entries of Pascal row three.
        (
            "Space a,b,c,d,e,f,g,h,j in 0..1; where f+d+e+a+b+c=3 & d+e+f+g+h+j=3; count".into(),
            56,
        ),
        // Duplicate zero positions carry weight independently.
        (
            "Space a,b,c,d,e,f,g,h,j in [0,0,1]; where a+b+c+d+e+f+g+h+j=2; count".into(),
            36 * 128,
        ),
        (
            format!("Space {} in 0..3; where u0=0; count", names(48).join(",")),
            4u128.pow(47),
        ),
        (
            "Space a,b,c,d,e,f,g,h,j in -1..1; where a+b>=1 & b+a<=0 & a+b+c=1; count".into(),
            0,
        ),
    ];
    let values = cases.iter().map(|(_, n)| n.to_string()).collect::<Vec<_>>();
    let inputs = cases
        .iter()
        .zip(&values)
        .map(|((q, _), v)| (q.as_str(), Some(v.as_str())))
        .collect::<Vec<_>>();
    super::certified_reductions::check(&inputs)
}
