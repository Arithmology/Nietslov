//! Closed words in permutations. The public declaration retains each
//! uniform draw without replacement and the factors in composition order.
use super::*;

fn letters(mut s: &str) -> Option<Vec<(char, bool)>> {
    let mut word = Vec::new();
    while !s.is_empty() {
        let id = s.chars().next()?;
        if !id.is_ascii_alphabetic() {
            return None;
        }
        s = &s[1..];
        let inverse = s.strip_prefix("^-1");
        word.push((id, inverse.is_some()));
        s = inverse.unwrap_or(s);
    }
    (!word.is_empty()).then_some(word)
}

pub(in crate::manifest) fn infer(s: &str) -> Option<Declaration> {
    let s = read::normalize(&s.replace("⁻¹", "^-1"))?;
    let (data, ask) = s.split_once(". How many ordered ")?;
    let (ids, data) = data.split_once(" of ")?;
    let ids = read::names(ids)?;
    let (n, def) = data.split_once(" letters")?;
    let n = read::number(n)?;
    if !(2..=AXES).contains(&n) {
        return None;
    }
    let (arity, word) = ask.strip_suffix("=identity")?.split_once(" satisfy ")?;
    let arity = match arity {
        "pairs" => 2,
        "triples" => 3,
        "quadruples" => 4,
        "quintuples" => 5,
        "sextuples" => 6,
        _ => read::number(arity.strip_suffix("-tuples")?)?,
    };
    if arity != ids.len() {
        return None;
    }
    let mut product = Vec::new();
    if def.is_empty() {
        product = letters(word)?;
    } else {
        let (params, body) = def.strip_prefix(" write [")?.split_once("]=")?;
        let [u, v]: [&str; 2] = read::names(params)?.try_into().ok()?;
        let body = letters(body)?;
        let mut rest = word;
        while !rest.is_empty() {
            let (args, tail) = rest.strip_prefix('[')?.split_once(']')?;
            let [a, b]: [&str; 2] = read::names(args)?.try_into().ok()?;
            if !ids.contains(&a) || !ids.contains(&b) {
                return None;
            }
            for &(id, inv) in &body {
                let x = if u.starts_with(id) {
                    a
                } else if v.starts_with(id) {
                    b
                } else {
                    return None;
                };
                product.push((x.as_bytes()[0] as char, inv));
                if product.len() > AXES {
                    return None;
                }
            }
            rest = tail;
        }
    }
    if product.is_empty()
        || product
            .iter()
            .any(|(id, _)| !ids.iter().any(|v| v.starts_with(*id)))
    {
        return None;
    }
    let mut d = read::scalars(&[], "integer", false);
    let domain = format!("0..{}", n - 1);
    for id in ids {
        d.unknowns.insert(
            id.to_string(),
            Unknown::Object(Object::Function {
                from: Axes::One(domain.clone()),
                to: Domain::Named(domain.clone()),
                sampling: Some(Sampling::Draw),
            }),
        );
    }
    let parts = product
        .into_iter()
        .map(|(id, inv)| {
            if inv {
                format!("{id}^-1")
            } else {
                id.to_string()
            }
        })
        .collect::<Vec<_>>();
    d.constraints.push(Constraint::Formula(format!(
        "compose({})=identity",
        parts.join(",")
    )));
    Some(d)
}

// Turn a permutation of labels into its matrix of integer indicators.
// A factor acts on columns. Inverse means transpose. Store each partial
// product once so the finite frontier can merge identical continuations.
pub(super) fn compile(c: &Compiler, d: &Declaration, word: &str) -> Result<String> {
    let bad = "expected permutations of the same labels";
    if !d.given.is_empty() || !matches!(&d.goal,Goal::Count(k) if k=="all") {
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
