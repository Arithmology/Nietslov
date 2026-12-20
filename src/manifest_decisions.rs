//! Decisions between two indexed sets. The stated quantity at each
//! intersection determines whether a cell is binary or nonnegative real.
use super::*;

fn list(s: &str) -> Option<Vec<i64>> {
    numbers(s.trim().strip_prefix('(')?.strip_suffix(')')?)
}

fn rows(s: &str, r: usize, c: usize) -> Option<Vec<Vec<i64>>> {
    let xs = goal::parts(s, ',')
        .ok()?
        .into_iter()
        .map(list)
        .collect::<Option<Vec<_>>>()?;
    (xs.len() == r && xs.iter().all(|row| row.len() == c)).then_some(xs)
}

// Row i sends one item, or all its supply, to columns j. The objective
// can use either the total cost or the product of the column totals.
fn decisions(weights: Vec<Vec<i64>>, supply: Option<(&[i64], &[i64])>) -> Option<Declaration> {
    let (m, n) = (weights.len(), weights.first()?.len());
    if !(1..=compile::AXES).contains(&m.saturating_mul(n)) {
        return None;
    }
    let mut d = scalars(&[], "integer", false);
    let id = table(&mut d, weights)?;
    let (a, b) = (format!("1..{m}"), format!("1..{n}"));
    let to = if supply.is_some() {
        "nonnegative"
    } else {
        "0..1"
    };
    d.unknowns.insert(
        "x".into(),
        Unknown::Object(Object::Function {
            from: Axes::Several(vec![a.clone(), b.clone()]),
            to: Domain::Named(to.into()),
            sampling: None,
        }),
    );
    if let Some((from, to)) = supply {
        let total = |v: &[i64]| v.iter().copied().map(i128::from).sum::<i128>();
        if from.len() != m
            || to.len() != n
            || from.iter().chain(to).any(|&v| v < 0)
            || total(from) != total(to)
        {
            return None;
        }
        for (i, v) in from.iter().enumerate() {
            d.constraints.push(Constraint::Formula(format!(
                "sum(j in {b}: x({},j))={v}",
                i + 1
            )));
        }
        for (j, v) in to.iter().enumerate() {
            d.constraints.push(Constraint::Formula(format!(
                "sum(i in {a}: x(i,{}))={v}",
                j + 1
            )));
        }
    } else {
        d.constraints.push(Constraint::Each {
            forall: [("i".into(), a.clone())].into(),
            filter: None,
            require: format!("sum(j in {b}: x(i,j))=1"),
        });
    }
    d.goal = Goal::Minimum(format!("sum(i in {a}, j in {b}: {id}(i,j)*x(i,j))"));
    Some(d)
}

fn goods(body: &str) -> Option<Declaration> {
    let (m, body) = body.split_once(" distinct goods to one of ")?;
    let (n, body) = body.split_once(" agents. Their additive values in item order are ")?;
    let (m, n) = (number(m)?, number(n)?);
    let (data, ask) = body.split_once(". ")?;
    let values = rows(data, n, m)?;
    if values.iter().flatten().any(|&v| v < 0) {
        return None;
    }
    let ask = prefix(
        ask,
        &[
            "find the greatest product of their ",
            "maximize the product of their ",
        ],
    )?;
    if number(ask.strip_suffix(" total values")?)? != n {
        return None;
    }
    let weights = (0..m)
        .map(|i| values.iter().map(|row| row[i]).collect())
        .collect();
    let mut d = decisions(weights, None)?;
    let id = d.given.keys().next()?;
    d.goal = Goal::Maximum(format!(
        "product(j in 1..{n}: sum(i in 1..{m}: {id}(i,j)*x(i,j)))"
    ));
    Some(d)
}

fn shipments(s: &str) -> Option<Declaration> {
    let (m, body) = s.split_once(" sources with supplies ")?;
    let (from, body) = body.split_once(" must serve ")?;
    let (n, body) = body.split_once(" destinations with demands ")?;
    let (to, body) = body.split_once(". The unit cost rows are ")?;
    let (data, ask) = body.split_once(". Shipments are nonnegative real quantities. ")?;
    if !matches!(ask, "Find the least total cost" | "Minimize total cost") {
        return None;
    }
    decisions(
        rows(data, number(m)?, number(n)?)?,
        Some((&list(from)?, &list(to)?)),
    )
}

fn depots(s: &str) -> Option<Declaration> {
    let (sites, s) = s.split_once(" have respective loads ")?;
    let (load, s) = s.split_once(". Place depots at exactly ")?;
    let (count, s) = s.split_once(" sites. Assign each site to a single depot. ")?;
    if s != "Minimize total load times Manhattan distance" {
        return None;
    }
    let sites = pairs(sites)?;
    let n = sites.len();
    let count = number(count)?;
    let load = list(load)?;
    if sites
        .iter()
        .enumerate()
        .any(|(i, p)| sites[..i].contains(p))
        || !(1..=n).contains(&count)
        || load.len() != n
        || load.iter().any(|&v| v < 0)
    {
        return None;
    }
    let mut weights = vec![];
    for (p, w) in sites.iter().zip(load) {
        let mut row = vec![];
        for q in &sites {
            let dist = p[0].abs_diff(q[0]).checked_add(p[1].abs_diff(q[1]))?;
            row.push(i64::try_from(dist).ok()?.checked_mul(w)?);
        }
        weights.push(row);
    }
    let mut d = decisions(weights, None)?;
    let a = format!("1..{n}");
    d.unknowns.shift_insert(
        0,
        "y".into(),
        Unknown::Object(Object::Function {
            from: Axes::One(a.clone()),
            to: Domain::Named("0..1".into()),
            sampling: None,
        }),
    );
    d.constraints.push(Constraint::Each {
        forall: [("i".into(), a.clone()), ("j".into(), a.clone())].into(),
        filter: None,
        require: "x(i,j)<=y(j)".into(),
    });
    d.constraints
        .push(Constraint::Formula(format!("sum(j in {a}: y(j))={count}")));
    Some(d)
}

fn labels(s: &str) -> Option<(i64, usize)> {
    let (a, b) = s.split_once(" through ")?;
    let lo = a.parse::<i64>().ok()?;
    let n = usize::try_from(b.parse::<i64>().ok()?.checked_sub(lo)?)
        .ok()?
        .checked_add(1)?;
    (n >= 2 && n.saturating_mul(n - 1) / 2 <= compile::AXES).then_some((lo, n))
}

fn edge(a: usize, b: usize) -> String {
    format!("e{a}t{b}")
}

// For i<j, the bit e(i,j) says i precedes j. A tournament is transitive
// iff no triple is a directed cycle. Each pair charges the earlier job's
// duration to the later job's completion time, at the latter's weight.
fn jobs(s: &str) -> Option<Declaration> {
    let (axis, s) =
        s.split_once(" one at a time without interruption or idle time from time zero. ")?;
    let (lo, n) = labels(axis)?;
    if n * (n - 1) * (n - 2) / 3 > compile::VALUES {
        return None;
    }
    let (durations, s) = s
        .strip_prefix("Durations are ")?
        .split_once(" and weights are ")?;
    let (weights, s) = s.split_once(". ")?;
    let d = list(durations)?;
    let w = list(weights)?;
    if d.len() != n || w.len() != n || d.iter().any(|&v| v <= 0) || w.iter().any(|&v| v < 0) {
        return None;
    }
    let mut model = scalars(&[], "integer", false);
    let mut cost = vec![];
    for i in 0..n {
        cost.push(d[i].checked_mul(w[i])?.to_string());
        for j in i + 1..n {
            let bit = edge(i, j);
            model
                .unknowns
                .insert(bit.clone(), Unknown::Scalar(Domain::Named("0..1".into())));
            cost.push(format!(
                "{}*{bit}+{}*(1-{bit})",
                d[i].checked_mul(w[j])?,
                d[j].checked_mul(w[i])?
            ));
            for k in j + 1..n {
                let t = format!("{bit}+{}-{}", edge(j, k), edge(i, k));
                model
                    .constraints
                    .push(Constraint::Formula(format!("{t}>=0")));
                model
                    .constraints
                    .push(Constraint::Formula(format!("{t}<=1")));
            }
        }
    }
    let ask =
        if let Some(s) = s.strip_prefix("The first member must precede the second in each pair ") {
            let (arcs, ask) = s.split_once(". ")?;
            let index = |k: i64| usize::try_from(k.checked_sub(lo)?).ok().filter(|&j| j < n);
            for pair in pairs(arcs)? {
                let (i, j) = (index(pair[0])?, index(pair[1])?);
                if i == j {
                    return None;
                }
                model.constraints.push(Constraint::Formula(format!(
                    "{}={}",
                    edge(i.min(j), i.max(j)),
                    usize::from(i < j)
                )));
            }
            ask
        } else {
            s
        };
    if ask != "Minimize the sum of weight times completion time" {
        return None;
    }
    model.goal = Goal::Minimum(cost.join("+"));
    Some(model)
}

// One edge enters and leaves each vertex. Requiring an outgoing edge
// from every nonempty proper subset excludes exactly disconnected covers.
fn circuit(s: &str) -> Option<Declaration> {
    let (axis, s) = s.split_once(". The cost from ")?;
    let (lo, n) = labels(axis)?;
    let end = 1usize.checked_shl(n as u32)?;
    // Each arc occurs in 2^(n-2) outgoing cuts. Even the shortest
    // occurrence needs four identifier bytes and a separator.
    if (end / 4).checked_mul(n * (n - 1) * 5)? > MAX_BYTES {
        return None;
    }
    let (a, s) = s.split_once(" to a different ")?;
    let (b, s) = s.split_once(" is ")?;
    if identifier(a)? == identifier(b)? {
        return None;
    }
    let (cost, ask) = s.split_once(". ")?;
    if ask != "Find the cheapest directed cycle visiting every city exactly once" {
        return None;
    }
    let (base, body) = cost.split_once(" plus the least nonnegative residue of ")?;
    let base = base.parse::<i64>().ok()?;
    let (expr, m) = body.split_once(" modulo ")?;
    let m = m.parse::<i64>().ok()?;
    if m <= 0 {
        return None;
    }
    let expr = formula(&scalars(&[a, b], "integer", false), expr)?;
    let mut d = scalars(&[], "integer", false);
    let mut price = vec![];
    for i in 0..n {
        let mut out = vec![];
        let mut incoming = vec![];
        for j in 0..n {
            if i == j {
                continue;
            }
            let x = edge(i, j);
            let weight = compile::indexed_integer(&expr, [(a, lo + i as i64), (b, lo + j as i64)])?
                .rem_euclid(m)
                .checked_add(base)?;
            d.unknowns
                .insert(x.clone(), Unknown::Scalar(Domain::Named("0..1".into())));
            price.push(format!("{weight}*{x}"));
            out.push(x);
            incoming.push(edge(j, i));
        }
        for star in [out, incoming] {
            d.constraints
                .push(Constraint::Formula(format!("{}=1", star.join("+"))));
        }
    }
    for mask in 1..end - 1 {
        let inside = |i: usize| mask & (1 << i) != 0;
        let mut leave = vec![];
        for i in (0..n).filter(|&i| inside(i)) {
            for j in (0..n).filter(|&j| !inside(j)) {
                leave.push(edge(i, j));
            }
        }
        d.constraints
            .push(Constraint::Formula(format!("{}>=1", leave.join("+"))));
    }
    d.goal = Goal::Minimizer(price.join("+"));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(s) = prefix(s, &["assign each of "]) {
        goods(s)
    } else if let Some(s) = prefix(s, &["the sites "]) {
        depots(s)
    } else if let Some(s) = prefix(s, &["a single machine executes jobs "]) {
        jobs(s)
    } else if let Some(s) = prefix(s, &["cities are numbered "]) {
        circuit(s)
    } else {
        shipments(s)
    }
}
