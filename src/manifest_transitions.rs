//! Relations and transition tables on finite labeled sets.
use super::*;

fn axis(n: usize) -> String {
    format!("0..{}", n - 1)
}
fn bits(shape: &[usize]) -> Option<Declaration> {
    let total = shape.iter().try_fold(1usize, |x, &y| x.checked_mul(y))?;
    if !(1..=compile::AXES).contains(&total) {
        return None;
    }
    let mut d = scalars(&[], "integer", false);
    d.unknowns.insert(
        "x".into(),
        Unknown::Object(Object::Function {
            from: if let [n] = shape {
                Axes::One(axis(*n))
            } else {
                Axes::Several(shape.iter().copied().map(axis).collect())
            },
            to: Domain::Named("0..1".into()),
            sampling: None,
        }),
    );
    Some(d)
}
fn every(d: &mut Declaration, axes: &[(&str, usize)], where_: Option<&str>, require: String) {
    d.constraints.push(Constraint::Each {
        forall: axes
            .iter()
            .map(|(i, n)| (i.to_string(), axis(*n)))
            .collect(),
        filter: where_.map(str::to_string),
        require,
    });
}

fn strict(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["on a labeled ", "are there on a labeled "])?;
    let n = number(s.strip_suffix("-element set")?)?;
    if n < 2 {
        return None;
    }
    let mut d = bits(&[n.checked_mul(n - 1)?])?;
    if n * (n - 1) * (n - 2) > compile::VALUES {
        return None;
    }
    // The diagonal is false. Transitivity through a two-cycle would
    // require a true diagonal, so at most one direction may be present.
    let edge = |i: usize, j: usize| format!("x({})", i * (n - 1) + j - usize::from(j > i));
    for i in 0..n {
        for j in (0..n).filter(|&j| j != i) {
            if i < j {
                d.constraints.push(Constraint::Formula(format!(
                    "{}+{}<=1",
                    edge(i, j),
                    edge(j, i)
                )));
            }
            for k in (0..n).filter(|&k| k != i && k != j) {
                d.constraints.push(Constraint::Formula(format!(
                    "{}*{}<={}",
                    edge(i, j),
                    edge(j, k),
                    edge(i, k)
                )));
            }
        }
    }
    Some(d)
}

fn operation(s: &str) -> Option<Declaration> {
    let values = if let Some(labels) = prefix(s, &["associative binary operations on {"]) {
        labels.strip_suffix('}')?
    } else {
        let (labels, extra) =
            prefix(s, &["binary operations on {"])?.split_once("} are associative")?;
        if !matches!(
            extra,
            "" | "? Keep all element labels and impose no identity or commutativity"
        ) {
            return None;
        }
        labels
    };
    let Domain::Values(labels) = sampling::set(values)? else {
        return None;
    };
    let n = labels.len();
    let mut d = bits(&[n, n, n])?;
    // Exactly one result per argument pair. For every possible output
    // compare the two parenthesizations using their intermediate label.
    let a = axis(n);
    every(
        &mut d,
        &[("i", n), ("j", n)],
        None,
        format!("sum(u in {a}: x(i,j,u))=1"),
    );
    every(
        &mut d,
        &[("i", n), ("j", n), ("k", n), ("v", n)],
        None,
        format!("sum(u in {a}: x(i,j,u)*x(u,k,v))=sum(u in {a}: x(j,k,u)*x(i,u,v))"),
    );
    Some(d)
}

fn words(dimension: &str) -> Option<(usize, usize)> {
    let d = number(dimension)?;
    let n = 1usize.checked_shl(u32::try_from(d).ok()?)?;
    (d > 0 && n <= compile::AXES).then_some((d, n))
}
fn monotone(s: &str) -> Option<Declaration> {
    let (dim, direction) = s.split_once("-dimensional Boolean cube to {0,1} are ")?;
    let op = match direction
        .strip_suffix(", including both constant maps")
        .unwrap_or(direction)
    {
        "nondecreasing in every coordinate" => "<=",
        "nonincreasing in every coordinate" => ">=",
        _ => return None,
    };
    let (width, n) = words(dim)?;
    let mut d = bits(&[n])?;
    // One comparison per upward cover suffices by transitivity.
    for i in 0..n {
        for k in 0..width {
            let j = i | 1 << k;
            if i != j {
                d.constraints
                    .push(Constraint::Formula(format!("x({i}){op}x({j})")));
            }
        }
    }
    Some(d)
}

fn cycle(s: &str) -> Option<Declaration> {
    let (dim, s) = s.split_once("-bit words once starting at ")?;
    let (width, n) = words(dim)?;
    let (start, adjacency) = s.split_once(". Consecutive words must differ in ")?;
    let step = adjacency.strip_suffix(" bit, including the last and first. How many such lists are there? Reversing the traversal gives a different list")?;
    if number(step)? != 1 {
        return None;
    }
    if start.len() != width || !start.bytes().all(|v| matches!(v, b'0' | b'1')) {
        return None;
    }
    let mut d = bits(&[n, width])?;
    for (i, v) in start.chars().enumerate() {
        d.constraints
            .push(Constraint::Formula(format!("x(0,{i})={v}")));
    }
    // All words are distinct. There are exactly as many positions as
    // words, and distance one is required also at the closing edge.
    let distance = format!("sum(k in {}: (x(i,k)-x(j,k))^2)", axis(width));
    every(
        &mut d,
        &[("i", n), ("j", n)],
        Some("j=i+1"),
        format!("{distance}=1"),
    );
    d.constraints.push(Constraint::Formula(format!(
        "sum(k in {}: (x(0,k)-x({},k))^2)=1",
        axis(width),
        n - 1
    )));
    if n > 2 {
        every(
            &mut d,
            &[("i", n), ("j", n)],
            Some(&format!("i+1<j&j-i<{}", n - 1)),
            format!("{distance}>=1"),
        );
    }
    Some(d)
}

fn ring(s: &str) -> Option<Declaration> {
    let (sites, s) = s.split_once(
        " labeled binary sites updates synchronously. For left, center and right values ",
    )?;
    let (ids, s) = s.split_once(" the next center value is ")?;
    let (rule, s) = s.split_once(". How many starting patterns return after ")?;
    let (steps, unit) = s
        .strip_suffix(", including shorter periods")?
        .split_once(' ')?;
    let (n, t) = (number(sites)?, number(steps)?);
    if n < 3 || unit != if t == 1 { "step" } else { "steps" } {
        return None;
    }
    let mut d = bits(&[n, t])?;
    let ids = names(ids)?;
    let [a, b, c]: [&str; 3] = ids.as_slice().try_into().ok()?;
    let expr = formula(&scalars(&ids, "integer", false), rule)?;
    if expr.contains(['/', '!', '<', '>', '=']) {
        return None;
    }
    // Prove the local rule is a total Boolean map before identifying
    // each starting state with its unique synchronous trajectory.
    for mask in 0..8 {
        let v =
            compile::indexed_integer(&expr, [(a, mask & 1), (b, (mask >> 1) & 1), (c, mask >> 2)])?;
        if !(0..=1).contains(&v) {
            return None;
        }
    }
    let inputs = [
        format!("x((i-1)%{n},j)"),
        "x(i,j)".into(),
        format!("x((i+1)%{n},j)"),
    ];
    let mut target = String::new();
    for ch in expr.chars() {
        if let Some(i) = ids.iter().position(|id| id.starts_with(ch)) {
            target.push_str(&inputs[i]);
        } else {
            target.push(ch);
        }
    }
    every(
        &mut d,
        &[("i", n), ("j", t)],
        None,
        format!("x(i,(j+1)%{t})={target}"),
    );
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(s) = prefix(s, &["how many ", "count "]) {
        if let Some(s) = prefix(
            s,
            &[
                "irreflexive, transitive binary relations ",
                "transitive, irreflexive binary relations ",
                "strict partial orders ",
            ],
        ) {
            return strict(s);
        }
        if let Some(s) = prefix(s, &["maps from the "]) {
            return monotone(s);
        }
        return operation(s);
    }
    if let Some(s) = prefix(s, &["list all "]) {
        return cycle(s);
    }
    ring(prefix(s, &["a ring of "])?)
}
