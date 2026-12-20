//! Recover local conditions on labeled sites. An undirected edge contributes
//! once to a sum, but both endpoints see it in a neighborhood comparison.
use super::*;
use indexmap::IndexSet;

#[path = "manifest_incidence.rs"]
mod incidence;

type Edges<'a> = Vec<(&'a str, &'a str)>;

fn neighbors<'a>(edges: &Edges<'a>, x: &str) -> Vec<&'a str> {
    edges
        .iter()
        .filter_map(|&(a, b)| {
            if a == x {
                Some(b)
            } else if b == x {
                Some(a)
            } else {
                None
            }
        })
        .collect()
}

fn observation(ask: &str, event: impl Fn(&str) -> Option<String>) -> Option<Goal> {
    let ask = prefix(
        ask,
        &[
            "what is the probability that ",
            "find the probability that ",
        ],
    )?;
    let (parts, op) = if let Some(body) = ask.strip_suffix(", including both") {
        (body.split_once(" or ")?, "|")
    } else if let Some(answer) = event(ask) {
        return Some(Goal::Probability(answer));
    } else {
        (ask.split_once(" and ")?, "&")
    };
    Some(Goal::Probability(format!(
        "({}){op}({})",
        event(parts.0)?,
        event(parts.1)?
    )))
}

fn edges_from<'a>(edges: &mut Edges<'a>, list: &'a str) -> Option<()> {
    for pair in list.split(',').map(str::trim) {
        let (a, b) = pair.split_at_checked(1)?;
        if b.len() != 1
            || !pair.bytes().all(|c| c.is_ascii_alphabetic())
            || a == b
            || edges.contains(&(a, b))
            || edges.contains(&(b, a))
        {
            return None;
        }
        edges.push((a, b));
    }
    Some(())
}

// A polygon boundary must be a single cycle, irrespective of how
// its edges were ordered or which endpoint was written first.
fn polygon(shape: &str, ids: &[&str], edges: &Edges<'_>) -> Option<()> {
    let n = match shape {
        "triangle" => 3,
        "quadrilateral" => 4,
        "pentagon" => 5,
        "hexagon" => 6,
        "heptagon" => 7,
        "octagon" => 8,
        "nonagon" => 9,
        "decagon" => 10,
        s => number(s.strip_suffix("-gon")?)?,
    };
    if ids.len() != n || ids.iter().any(|id| neighbors(edges, id).len() != 2) {
        return None;
    }
    let mut pending = vec![*ids.first()?];
    let mut visited = IndexSet::new();
    while let Some(x) = pending.pop() {
        if visited.insert(x) {
            pending.extend(neighbors(edges, x));
        }
    }
    (visited.len() == n).then_some(())
}

fn proper(body: &str) -> Option<Declaration> {
    let (labels, body) = body.split_once(" of a labeled ")?;
    let (shape, body) = body.split_once(" with edges ")?;
    let (graph, rest) = body.split_once(". ")?;
    let (boundary, extra) = graph
        .split_once(" and chords ")
        .map_or((graph, None), |(a, b)| (a, Some(b)));
    let mut edges = vec![];
    edges_from(&mut edges, boundary)?;
    let ids = edges
        .iter()
        .flat_map(|&(a, b)| [a, b])
        .collect::<IndexSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    if shape != "graph" {
        polygon(shape, &ids, &edges)?;
    }
    if let Some(chords) = extra {
        edges_from(&mut edges, chords)?;
        if edges
            .iter()
            .any(|(a, b)| !ids.contains(a) || !ids.contains(b))
        {
            return None;
        }
    }
    let mut d = arrays::named(std::slice::from_ref(&ids), sampling::set(labels)?)?;
    for (a, b) in &edges {
        d.constraints.push(Constraint::Formula(format!("{a}!={b}")));
    }
    let ask = if let Some(rest) = prefix(rest, &["given that the sum of the "]) {
        let (count, rest) = rest.split_once(" color labels is ")?;
        if number(count)? != ids.len() {
            return None;
        }
        let (parity, ask) = rest.split_once(", ")?;
        let r = match parity {
            "even" => 0,
            "odd" => 1,
            _ => return None,
        };
        d.constraints.push(Constraint::Formula(format!(
            "mod(abs({}),2)={r}",
            ids.join("+")
        )));
        ask
    } else {
        rest
    };
    d.goal = observation(ask, |s| {
        let pair = s.strip_suffix(" have the same color")?;
        let (a, b) = pair.split_once(" and ")?;
        (d.unknowns.contains_key(a) && d.unknowns.contains_key(b)).then(|| format!("{a}={b}"))
    })?;
    Some(d)
}

fn shape(s: &str) -> Option<(usize, usize)> {
    let (a, b) = s.split_once(" by ")?;
    let (r, c) = (number(a)?, number(b)?);
    (1..=compile::AXES)
        .contains(&r.saturating_mul(c))
        .then_some((r, c))
}

fn heights(body: &str) -> Option<Declaration> {
    let (size, body) = body.split_once(" height arrays with rows ")?;
    let (r, c) = shape(size)?;
    let (cells, body) = body.split_once(", each entry in {")?;
    let (values, body) = body.split_once("}, total height ")?;
    let (total, body) = body.split_once(", ")?;
    let rows = arrays::groups(cells)?;
    if rows.len() != r || rows.iter().any(|row| row.len() != c) {
        return None;
    }
    let mut d = arrays::named(&rows, sampling::set(values)?)?;
    let sum = rows.iter().flatten().copied().collect::<Vec<_>>().join("+");
    d.constraints.push(Constraint::Formula(format!(
        "{sum}={}",
        total.parse::<i32>().ok()?
    )));
    let (condition, ask) = body.split_once(". ")?;
    let mut edges = vec![];
    for (i, row) in rows.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if i > 0 {
                edges.push((rows[i - 1][j], x));
            }
            if j > 0 {
                edges.push((row[j - 1], x));
            }
        }
    }
    let (facts, energy) = condition
        .split_once(" and sum of squared differences across the ")
        .map_or((condition, None), |(a, b)| (a, Some(b)));
    for test in facts.split(" and ") {
        let cmp = formula(&d, test)?;
        if !cmp.contains(['<', '>', '=']) {
            return None;
        }
        d.constraints.push(Constraint::Formula(cmp));
    }
    if let Some(test) = energy {
        let (n, limit) = test.split_once(" horizontal and vertical unit edges ")?;
        if number(n)? != edges.len() || edges.is_empty() {
            return None;
        }
        let (op, bound) = sampling::bound(limit)?;
        let sum = edges
            .iter()
            .map(|(a, b)| format!("({a}-{b})^2"))
            .collect::<Vec<_>>()
            .join("+");
        d.constraints
            .push(Constraint::Formula(format!("{sum}{op}{bound}")));
    }
    d.goal = observation(ask, |s| {
        let (x, test) = s.split_once(' ')?;
        let op = match test.strip_prefix("is ").unwrap_or(test) {
            "strictly higher than each of its neighbors" => ">",
            "strictly lower than each of its neighbors" => "<",
            _ => return None,
        };
        let row = neighbors(&edges, x);
        (!row.is_empty()).then(|| {
            row.iter()
                .map(|y| format!("{x}{op}{y}"))
                .collect::<Vec<_>>()
                .join("&")
        })
    })?;
    Some(d)
}

// Binary functions use one bit per site or per positively directed
// reference edge. Do not introduce variables for the reverse edges.
fn grid((r, c): (usize, usize), sites: Option<&str>) -> Option<Declaration> {
    let (a, b) = (format!("1..{r}"), format!("1..{c}"));
    let mut d = scalars(&[], "integer", false);
    let bits = Unknown::Object(Object::Function {
        from: Axes::Several(vec![a.clone(), b.clone()]),
        to: Domain::Named("0..1".into()),
        sampling: None,
    });
    d.unknowns.insert("x".into(), bits.clone());
    let each = |filter, require| Constraint::Each {
        forall: [("i".into(), a.clone()), ("j".into(), b.clone())].into(),
        filter,
        require,
    };
    if let Some(ask) = sites {
        for (index, n, next) in [("i", r, "i+1,j"), ("j", c, "i,j+1")] {
            if n > 1 {
                d.constraints.push(each(
                    Some(format!("{index}<{n}")),
                    format!("x(i,j)+x({next})<=1"),
                ));
            }
        }
        d.goal = match ask {
            "How many such subsets are there" => Goal::Count("all".into()),
            _ => {
                let what = prefix(
                    ask,
                    &[
                        "what is the expected number of ",
                        "find the expected number of ",
                    ],
                )?;
                let term = match what {
                    "chosen sites" => "x(i,j)",
                    "unchosen sites" => "1-x(i,j)",
                    _ => return None,
                };
                Goal::Expectation(format!("sum(i in {a}, j in {b}: {term})"))
            }
        };
    } else {
        // A periodic axis of length two would require a decision about
        // parallel edges. A unit axis would introduce loops.
        if r.min(c) < 3 || r * c > compile::AXES / 2 {
            return None;
        }
        d.unknowns.insert("y".into(), bits);
        // Outgoing arrows are x + y plus the complements of the two
        // preceding bits. Two outgoing is exactly zero divergence.
        d.constraints.push(each(
            None,
            format!("x(i,j)+y(i,j)=x(i,(j-2)%{c}+1)+y((i-2)%{r}+1,j)"),
        ));
    }
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(body) = prefix(s, &["choose uniformly among "]) {
        return match body.strip_prefix("proper colorings with colors ") {
            Some(graph) => proper(graph),
            None => heights(body),
        };
    }
    if let Some(body) = prefix(s, &["choose a subset of a "]) {
        let (size, body) = body.split_once(" array of sites uniformly among all subsets ")?;
        let (condition, rest) = body.split_once(". ")?;
        if condition != "containing no horizontal or vertical nearest neighbors" {
            return None;
        }
        let ask = rest.strip_prefix("Include the empty set and use open boundaries. ")?;
        let square = size.strip_suffix(" square");
        let (r, c) = shape(square.unwrap_or(size))?;
        if square.is_some() && r != c {
            return None;
        }
        return grid((r, c), Some(ask));
    }
    let Some(body) = prefix(s, &["orient every edge of the labeled "]) else {
        return incidence::infer(s);
    };
    let (size, condition) = body.split_once(" periodic square grid so that ")?;
    let (enter, leave) = condition
        .strip_suffix(" leave at every vertex. How many orientations are possible")?
        .split_once(" arrows enter and ")?;
    if number(enter)? != 2 || number(leave)? != 2 {
        return None;
    }
    grid(shape(size)?, None)
}
