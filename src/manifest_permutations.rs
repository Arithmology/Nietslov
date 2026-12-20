//! Closed words in permutations. The public declaration retains each
//! uniform draw without replacement and the factors in composition order.
use super::*;

// Turn a permutation of labels into its matrix of integer indicators.
// A factor acts on columns. Inverse means transpose. Store each partial
// product once so the finite frontier can merge identical continuations.
pub(super) fn compile(c: &Compiler, d: &Declaration, word: &str) -> Result<String> {
    let bad = "expected permutations of the same labels";
    if !d.definitions.is_empty()
        || !d.given.is_empty()
        || !matches!(&d.goal,Goal::Count(k) if k=="all")
    {
        return Err(bad.into());
    }
    let mut vars = vec![];
    let mut guards = vec![];
    let mut tables = Names::new();
    let mut labels = Vec::new();
    let mut defs = Vec::new();
    let mut define = |body: String| {
        let id = format!("t{}", defs.len());
        defs.push(format!("let {id}={body}"));
        id
    };
    let factors = word.split(',').map(str::trim).collect::<Vec<_>>();
    for (id, x) in &d.unknowns {
        let Unknown::Object(Object::Function {
            from: Axes::One(a),
            to: Domain::Named(b),
            sampling: Some(Sampling::Draw),
        }) = x
        else {
            return Err(bad.into());
        };
        let axis = c.axis(a)?;
        if axis.len() < 2 || axis != c.axis(b)? || !labels.is_empty() && labels != axis {
            return Err(bad.into());
        }
        labels = axis;
        let n = labels.len();
        if (d.unknowns.len() + factors.len()).saturating_mul(n * n) > AXES {
            return Err(LIMIT.into());
        }
        let images = labels
            .iter()
            .map(|&v| c.cells[id][&vec![v]].clone())
            .collect::<Vec<_>>();
        for (i, u) in images.iter().enumerate() {
            guards.extend(images[..i].iter().map(|v| format!("{u}!={v}")));
        }
        let mut matrix = vec![];
        for i in 0..n {
            for v in &images {
                matrix.push(define(format!("max(0,1-({v}-{i})^2)")));
            }
        }
        tables.insert(id.clone(), matrix);
        vars.extend(images);
    }
    let n = labels.len();
    let mut product: Vec<String> = vec![];
    for term in factors {
        let inverse = term.strip_suffix("^-1");
        let p = tables.get(inverse.unwrap_or(term)).ok_or(bad)?;
        let entry = |i: usize, j: usize| {
            if inverse.is_some() {
                &p[j * n + i]
            } else {
                &p[i * n + j]
            }
        };
        let mut next = Vec::with_capacity(n * n);
        for i in 0..n {
            for j in 0..n {
                next.push(if product.is_empty() {
                    entry(i, j).clone()
                } else {
                    define(
                        (0..n)
                            .map(|k| format!("{}*{}", product[i * n + k], entry(k, j)))
                            .collect::<Vec<_>>()
                            .join("+"),
                    )
                });
            }
        }
        product = next;
    }
    // A permutation is the identity iff it fixes every label.
    guards.extend((0..n).map(|i| format!("{}=1", product[i * n + i])));
    Ok(format!(
        "Space {} in 0..{}; {}; where {}; count",
        vars.join(","),
        n - 1,
        defs.join("; "),
        guards.join(" & ")
    ))
}
