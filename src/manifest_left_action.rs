//! A commutative unital product is associative exactly when all the
//! left multiplication matrices commute. The unit contributes I.
use super::*;

fn column(s: &str, ids: &[&str], d: &mut Declaration) -> Option<Vec<Entry>> {
    let mut col = vec![None; ids.len() + 1];
    let compact = s.replace(' ', "");
    for term in compact.split('+') {
        if term.is_empty() {
            return None;
        }
        let (index, coefficient) = ids
            .iter()
            .enumerate()
            .find_map(|(i, id)| {
                let c = term.strip_suffix(id)?;
                Some((
                    i + 1,
                    if c.is_empty() {
                        "1"
                    } else {
                        c.strip_suffix('*').unwrap_or(c)
                    },
                ))
            })
            .unwrap_or((0, term));
        let v = if let Ok(x) = coefficient.parse::<i64>() {
            Entry::Integer(x)
        } else {
            let name = label(coefficient)?;
            if ids.contains(&name) {
                return None;
            }
            d.unknowns
                .entry(name.into())
                .or_insert_with(|| Unknown::Scalar(Domain::Named("real".into())));
            Entry::Symbol(name.into())
        };
        if col[index].replace(v).is_some() {
            return None;
        }
    }
    Some(
        col.into_iter()
            .map(|e| e.unwrap_or(Entry::Integer(0)))
            .collect(),
    )
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    let s = prefix(
        s,
        &["a unital commutative associative real algebra has basis (1,"],
    )?;
    let (basis, s) = s.split_once("). The products satisfy ")?;
    let (table, s) = s.split_once(". ")?;
    let (traces, ask) = s.split_once(". ")?;
    let ids = names(basis)?;
    let n = ids.len();
    if !(2..=3).contains(&n) {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    let mut values = Names::new();
    let pair = |a: &str, b: &str| format!("{}{}", a.min(b), a.max(b));
    for row in table.split(',') {
        let (monomial, rhs) = row.trim().split_once('=')?;
        let key = monomial.trim();
        let (i, j) = if let Some(base) = key.strip_suffix("^2") {
            (base, base)
        } else if let Some((a, b)) = key.split_once('*') {
            (a.trim(), b.trim())
        } else {
            (key.get(..1)?, key.get(1..)?)
        };
        if !ids.contains(&i)
            || !ids.contains(&j)
            || values
                .insert(pair(i, j), column(rhs, &ids, &mut d)?)
                .is_some()
        {
            return None;
        }
    }
    for (i, &id) in ids.iter().enumerate() {
        let mut entries = vec![vec![]; n + 1];
        for (r, row) in entries.iter_mut().enumerate() {
            row.push(Entry::Integer(i64::from(r == i + 1)));
            for &j in &ids {
                row.push(values.get(&pair(id, j))?[r].clone())
            }
        }
        d.given.insert(id.into(), Given::Matrix { entries });
        for j in &ids[..i] {
            d.constraints.push(Constraint::Formula(format!(
                "matrix_equal({j}*{id},{id}*{j})"
            )));
        }
    }
    for fact in traces.split(" and ") {
        let (id, t) = prefix(fact, &["multiplication by "])?.split_once(" has trace ")?;
        if !ids.contains(&id) {
            return None;
        }
        let v = t.parse::<i64>().ok()?;
        d.constraints
            .push(Constraint::Formula(format!("trace({id})={v}")));
    }
    let (goal, q) = objective(ask)?;
    let (op, expr) = operation(q)?;
    let expr = expr.strip_prefix("multiplication by ")?;
    if expr
        .chars()
        .any(|c| c.is_ascii_alphabetic() && !ids.contains(&c.to_string().as_str()))
    {
        return None;
    }
    d.goal = goal(format!("{op}({})", formula(&d, expr)?));
    Some(d)
}
