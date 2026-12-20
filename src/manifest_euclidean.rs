//! Infer dimensions and quantifiers from complete Euclidean statements.
use super::*;

fn dimension(s: &str) -> Option<usize> {
    let s = optional(s, &["Euclidean ", "real "]);
    if s == "plane" {
        return Some(2);
    }
    let n = ["-space", " dimensions", "-dimensional Euclidean space"]
        .iter()
        .find_map(|x| s.strip_suffix(x))?;
    number(n)
}
fn take_number(s: &str) -> Option<(usize, &str)> {
    let (a, b) = s.split_once(' ')?;
    Some((number(a)?, b))
}
fn pairs(n: usize, s: &str) -> Option<bool> {
    let s = optional(s, &["all ", "the "]);
    let (size, kind) = take_number(s).map_or((None, s), |(k, s)| (Some(k), s));
    let (ordered, count) = match kind {
        "ordered pairs, including the diagonal" | "ordered pairs including the diagonal" => {
            (true, n * n)
        }
        "unordered pairs" | "pairs of different points" => (false, n * (n - 1) / 2),
        _ => return None,
    };
    (size.is_none() || size == Some(count)).then_some(ordered)
}

fn restriction(d: &mut Declaration, pair: bool, require: &str) {
    let mut forall = Names::from([("i".into(), "points".into())]);
    if pair {
        forall.insert("j".into(), "points".into());
    }
    d.constraints.push(Constraint::Each {
        forall,
        filter: pair.then(|| "i<j".into()),
        require: require.into(),
    })
}

fn symbol_range(s: &str, n: usize) -> Option<(&str, &str)> {
    let (a, b) = s.split_once(" through ")?;
    let (end, rest) = b.split_once(" in ")?;
    let id = a.strip_suffix('1')?.trim_end_matches('_');
    (id.len() == 1
        && id.as_bytes()[0].is_ascii_alphabetic()
        && (end == format!("{id}{n}") || end == format!("{id}_{n}")))
    .then_some((id, rest))
}

// Bilinearity turns a signed sum of vector products into dot products.
// Resolve every label against the full list, including unused vectors.
pub(super) fn signed(s: &str) -> Option<Vec<(bool, &str)>> {
    let mut parts = vec![];
    for group in goal::parts(s, '+').ok()? {
        for (i, t) in goal::parts(group, '-').ok()?.into_iter().enumerate() {
            let t = t.trim();
            if t.is_empty() {
                return None;
            }
            parts.push((i != 0, t));
        }
    }
    Some(parts)
}

fn linear(s: &str, labels: &[&str]) -> Option<Vec<(bool, usize)>> {
    let s = s.trim();
    let s = s
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(s);
    signed(s)?
        .into_iter()
        .map(|(minus, label)| Some((minus, 1 + labels.iter().position(|&x| x == label)?)))
        .collect()
}

fn correlations(s: &str) -> Option<Declaration> {
    let (list, s) = s.split_once(" be ")?;
    let labels = list.split(',').map(str::trim).collect::<Vec<_>>();
    for (i, id) in labels.iter().enumerate() {
        if !id.starts_with(|c: char| c.is_ascii_alphabetic())
            || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
            || labels[..i].contains(id)
        {
            return None;
        }
    }
    let (space, query) =
        prefix(s, &["real unit vectors in ", "unit vectors in "])?.split_once(". ")?;
    let dim = dimension(space)?;
    let count = labels.len();
    if dim == 0 || count > 128 || dim > 128 {
        return None;
    }
    let (which, s) = if let Some(rest) = prefix(query, &["maximize "]) {
        (Goal::Maximum as Objective, rest)
    } else if let Some(rest) = prefix(query, &["minimize "]) {
        (Goal::Minimum as Objective, rest)
    } else {
        objective(query)?
    };
    let expr = prefix(s, &["the square of ", "square of "])?;
    let mut target = String::new();
    for (negative, product) in signed(expr)? {
        let (a, b) = product.split_once('*')?;
        let right = linear(b, &labels)?;
        for (left_minus, i) in linear(a, &labels)? {
            for &(right_minus, j) in &right {
                if target.len() > 65536 {
                    return None;
                }
                if negative ^ left_minus ^ right_minus {
                    target.push('-')
                } else if !target.is_empty() {
                    target.push('+')
                }
                target.push_str(&format!("dot(v({i}),v({j}))"));
            }
        }
    }
    let mut d = scalars(&[], "real", false);
    d.given
        .insert("points".into(), Given::Exact(format!("1..{count}")));
    d.unknowns.insert(
        "v".into(),
        Unknown::Object(Object::Vectors {
            count,
            dimension: dim,
        }),
    );
    restriction(&mut d, false, "norm2(v(i))=1");
    d.goal = which(format!("({target})^2"));
    Some(d)
}

pub(super) fn subscripts(text: &str) -> Option<Declaration> {
    let mut ascii = String::new();
    if text.len() > 4096 {
        return None;
    }
    for c in text.chars() {
        ascii.push(match c {
            '₀'..='₉' => (b'0' + (c as u32 - '₀' as u32) as u8) as char,
            'ᵢ' => 'i',
            'ⱼ' => 'j',
            _ => c,
        })
    }
    infer(&normalize(&ascii)?)
}
// Switch pairwise separation on only when both points are active.
// Inactive unit vectors can always be supplied by repetition.
fn sites(s: &str) -> Option<Declaration> {
    let (n, s) = take_number(s)?;
    let (space, s) = s
        .strip_prefix("labeled sites on the unit sphere in ")?
        .split_once(", where the sites may be chosen freely and inactive sites may coincide, ")?;
    let dim = dimension(space)?;
    let bound = prefix(
        s,
        &["how many can be active if every two active sites have distance at least "],
    )?;
    let square = number(bound)?.checked_pow(2)?;
    if !(2..=64).contains(&n) || !(1..=16).contains(&dim) {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    d.given
        .insert("points".into(), Given::Exact(format!("1..{n}")));
    d.unknowns.insert(
        "P".into(),
        Unknown::Object(Object::Vectors {
            count: n,
            dimension: dim,
        }),
    );
    d.unknowns.insert("b".into(), family(n, "real"));
    restriction(&mut d, false, "norm2(P(i))=1");
    restriction(&mut d, false, "b(i)^2=b(i)");
    let k = if square == 1 {
        String::new()
    } else {
        format!("{square}*")
    };
    restriction(&mut d, true, &format!("distance2(P(i),P(j))>={k}b(i)*b(j)"));
    d.goal = Goal::Maximum("sum(i in points:b(i))".into());
    Some(d)
}

pub(super) fn infer(text: &str) -> Option<Declaration> {
    if let Some(s) = prefix(text, &["from "]) {
        return sites(s);
    }
    let s = optional(text, &["for ", "choose ", "let "]);
    if s.contains(" be ") {
        return frame(s).or_else(|| correlations(s));
    }
    let (n, s) = take_number(s)?;
    if !(2..=128).contains(&n) {
        return None;
    }
    let distinct = prefix(s, &["distinct "]).is_some();
    let s = optional(s, &["distinct ", "labeled "]);
    let (head, q) = split(s, &[". ", ", "])?;
    let mut d = scalars(&[], "real", false);
    d.given
        .insert("points".into(), Given::Exact(format!("1..{n}")));
    let mut id = "v";
    let mut sphere = true;
    let h = optional(head, &["points lie ", "points "]);
    let dim = if let Some(rest) = prefix(h, &["on the unit sphere in "]) {
        if h == head {
            return None;
        }
        dimension(rest)?
    } else if let Some(rest) = prefix(h, &["in the ", "in "]) {
        if h == head {
            return None;
        }
        if distinct && rest.ends_with(" may coincide") {
            return None;
        }
        sphere = false;
        dimension(rest.strip_suffix(" may coincide").unwrap_or(rest))?
    } else {
        let h = prefix(head, &["real unit vectors ", "unit vectors "])?;
        if let Some(body) = prefix(h, &["in "]) {
            if let Some((where_, value)) = body.split_once(" sum to a vector of squared norm ") {
                d.constraints.push(Constraint::Formula(format!(
                    "norm2(sum(v))={}",
                    number(value)?
                )));
                dimension(where_)?
            } else {
                dimension(body)?
            }
        } else {
            let (symbol, where_) = symbol_range(h, n)?;
            id = symbol;
            dimension(where_)?
        }
    };
    if dim == 0 || dim > 128 {
        return None;
    }
    d.unknowns.insert(
        id.into(),
        Unknown::Object(Object::Vectors {
            count: n,
            dimension: dim,
        }),
    );
    let squared = format!("distance2({id}(i),{id}(j))");
    if sphere {
        restriction(&mut d, false, &format!("norm2({id}(i))=1"));
    }
    if distinct {
        restriction(&mut d, true, &format!("{squared}>0"));
    }
    let q = if let Some(rest) = prefix(q, &["no two are more than "]) {
        let (bound, rest) = split(rest, &[" unit apart. ", " units apart. "])?;
        restriction(
            &mut d,
            true,
            &format!("{squared}<={}", number(bound)?.checked_pow(2)?),
        );
        rest
    } else {
        q
    };
    let (goal, expr) = if let Some(rest) = prefix(q, &["minimize "]) {
        (Goal::Minimum as Objective, rest)
    } else if let Some(rest) = prefix(q, &["maximize "]) {
        (Goal::Maximum as Objective, rest)
    } else if let Some(rest) = prefix(q, &["what is the largest attainable value of "]) {
        (Goal::Maximum as Objective, rest)
    } else {
        objective(q)?
    };
    let expr = optional(expr, &["the "]);
    let result = if expr == "determinant of their Gram matrix" {
        format!("gram_det({id})")
    } else if let Some(vol) = expr
        .strip_prefix("squared ")
        .and_then(|s| s.strip_suffix("-dimensional volume of their convex hull"))
    {
        if number(vol)? != dim || n != dim + 1 {
            return None;
        }
        format!("simplex_volume2({id})")
    } else {
        let (quant, body) = if let Some(s) = prefix(expr, &["sum of "]) {
            ("sum", s)
        } else {
            ("min", prefix(expr, &["smallest "])?)
        };
        let (kind, over) = split(body, &[" over ", " among "])?;
        let ordered = pairs(n, over)?;
        let term = match kind {
            "squared distances"
            | "squared Euclidean distances"
            | "squared Euclidean distance"
            | "squared distance" => squared,
            "reciprocal Euclidean distances" | "reciprocal distances" => {
                format!("inverse_distance({id}(i),{id}(j))")
            }
            "squared inner products" | "squared dot products" => format!("dot({id}(i),{id}(j))^2"),
            k if k == format!("({id}i*{id}j)^2") || k == format!("({id}_i*{id}_j)^2") => {
                format!("dot({id}(i),{id}(j))^2")
            }
            _ => return None,
        };
        let filter = if ordered { "" } else { " where i<j" };
        format!("{quant}(i in points,j in points{filter}: {term})")
    };
    d.goal = goal(result);
    Some(d)
}

// A coordinate frame names each entry, so scalar expressions can use
// individual components in addition to the norm and orthogonality data.
fn frame(s: &str) -> Option<Declaration> {
    let (left, rest) = s.split_once(" be ")?;
    let (space, q) = prefix(
        rest,
        &["orthogonal unit vectors in ", "orthonormal vectors in "],
    )?
    .split_once(". ")?;
    let dim = dimension(space)?;
    let mut ids = Vec::new();
    let mut groups = Vec::new();
    let mut facts = Vec::new();
    for tuple in left.split(" and ") {
        let v = names(tuple.strip_prefix('(')?.strip_suffix(')')?)?;
        if v.len() != dim || v.iter().any(|id| ids.contains(id)) {
            return None;
        }
        ids.extend(v.iter().copied());
        facts.push(Constraint::Formula(format!(
            "{}=1",
            v.iter()
                .map(|x| format!("{x}^2"))
                .collect::<Vec<_>>()
                .join("+")
        )));
        for w in &groups {
            let dot = v
                .iter()
                .zip(w)
                .map(|(x, y)| format!("{x}*{y}"))
                .collect::<Vec<_>>()
                .join("+");
            facts.push(Constraint::Formula(format!("{dot}=0")))
        }
        groups.push(v);
    }
    if groups.len() < 2 || groups.len() > dim {
        return None;
    }
    let mut d = scalars(&ids, "real", false);
    d.constraints = facts;
    conclusion(&mut d, q)?;
    Some(d)
}

// Infer exactly the coordinates bound by the stated Euclidean domain.
pub(super) fn extremum(goal: Objective, body: &str) -> Option<Declaration> {
    let (expr, scope) = split(body, &[" over ", " on "])?;
    let scope = optional(scope, &["the entire ", "the ", "all of "]);
    let (vars, fact) = if let Some(eq) = prefix(scope, &["real sphere ", "real circle "]) {
        let (lhs, rhs) = eq.split_once('=')?;
        let ids = lhs
            .split('+')
            .map(|x| {
                let v = x.trim().strip_suffix("^2")?.trim();
                (v.len() == 1).then(|| v.as_bytes()[0] as char)
            })
            .collect::<Option<Vec<_>>>()?;
        if ids.len() < 2
            || scope.starts_with("real circle ") && ids.len() != 2
            || rhs.trim().parse::<crate::Rational>().ok()? <= num_traits::Zero::zero()
        {
            return None;
        }
        (ids, Some(eq))
    } else {
        let dim = dimension(scope.strip_prefix("real ")?)?;
        let mut ids = Vec::new();
        for x in expr.chars().filter(char::is_ascii_alphabetic) {
            if !ids.contains(&x) {
                ids.push(x)
            }
        }
        if ids.len() != dim || dim == 0 {
            return None;
        }
        (ids, None)
    };
    let vars = vars
        .iter()
        .map(char::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let mut d = scalars(&names(&vars)?, "real", false);
    if let Some(fact) = fact {
        conditions(&mut d, fact)?
    }
    let expr = optional(
        expr,
        &[
            "the homogeneous quartic ",
            "the polynomial ",
            "the quadratic ",
            "the quartic ",
        ],
    );
    d.goal = goal(formula(&d, expr)?);
    Some(d)
}
