//! Read weighted edges into indexed equations. Node names remain visible
//! as one-based indices, and all unknown node values stay in the model.
use super::*;

type Table = Vec<Vec<i64>>;
#[path = "manifest_states.rs"]
mod states;

fn matrix(w: Table) -> Given {
    Given::Matrix {
        entries: w
            .into_iter()
            .map(|row| row.into_iter().map(Entry::Integer).collect())
            .collect(),
    }
}

fn label(s: &str) -> Option<&str> {
    (s.len() == 1 && s.as_bytes()[0].is_ascii_uppercase()).then_some(s)
}

fn index(labels: &[&str], name: &str) -> Option<usize> {
    labels.iter().position(|&s| s == name)
}

fn arc(s: &str) -> Option<(&str, &str)> {
    let (a, b) = s.split_at_checked(1)?;
    Some((label(a)?, label(b)?))
}

fn edge(table: &mut Table, labels: &[&str], a: &str, b: &str, weight: &str) -> Option<()> {
    let v = &mut table[index(labels, a)?][index(labels, b)?];
    let w = weight.parse::<i64>().ok()?;
    if *v != 0 || w <= 0 {
        return None;
    }
    *v = w;
    Some(())
}

// A positive-weight path to a boundary node from every interior node
// rules out a free component and ensures absorption in the finite walk.
fn reaches(w: &Table, targets: &[usize]) -> bool {
    let mut reached = vec![false; w.len()];
    for &i in targets {
        reached[i] = true
    }
    for _ in 0..w.len() {
        for (i, row) in w.iter().enumerate() {
            if row.iter().zip(&reached).any(|(&n, &yes)| yes && n > 0) {
                reached[i] = true
            }
        }
    }
    reached.into_iter().all(|v| v)
}

fn model(w: Table, labels: &[&str], equation: &str, filter: Option<String>) -> Option<Declaration> {
    let n = w.len();
    if !(2..=32).contains(&n) || (!labels.is_empty() && n != labels.len()) {
        return None;
    }
    let mut d = scalars(&[], "real", false);
    for (i, &id) in labels.iter().enumerate() {
        if d.given
            .insert(label(id)?.into(), Given::Integer(i as i64 + 1))
            .is_some()
        {
            return None;
        }
    }
    d.given
        .insert("nodes".into(), Given::Exact(format!("1..{n}")));
    d.given.insert("w".into(), matrix(w));
    d.unknowns.insert(
        "v".into(),
        Unknown::Object(Object::Function {
            from: Axes::One("nodes".into()),
            to: Domain::Named("real".into()),
            sampling: None,
        }),
    );
    d.constraints.push(Constraint::Each {
        forall: Names::from([("i".into(), "nodes".into())]),
        filter,
        require: equation.into(),
    });
    Some(d)
}

fn boundary(
    w: Table,
    labels: &[&str],
    conditions: [(&str, &str); 2],
    equation: &str,
    query: String,
) -> Option<Declaration> {
    let [(a, x), (b, y)] = conditions;
    if a == b || labels.len() < 3 || !reaches(&w, &[index(labels, a)?, index(labels, b)?]) {
        return None;
    }
    let mut d = model(w, labels, equation, Some(format!("i!={a} & i!={b}")))?;
    for (name, value) in [(a, x), (b, y)] {
        let q = value.parse::<crate::Rational>().ok()?;
        d.constraints
            .push(Constraint::Formula(format!("v({name})={q}")))
    }
    d.goal = Goal::Find(query);
    Some(d)
}

fn circuit(s: &str) -> Option<Declaration> {
    let (nodes, body) = prefix(s, &["an undirected electrical network has nodes "])?
        .split_once(". The edges and conductances are ")?;
    let labels = names(nodes)?;
    let (edges, rest) = body.split_once(". Set ")?;
    let mut w = vec![vec![0; labels.len()]; labels.len()];
    for e in edges.split(',') {
        let (ab, n) = e.trim().split_once(' ')?;
        let (a, b) = arc(ab)?;
        edge(&mut w, &labels, a, b, n)?;
        edge(&mut w, &labels, b, a, n)?;
    }
    let (voltages, rest) = rest.split_once(". ")?;
    let q=optional(rest,&[
        "Currents are conductance times potential drop, with zero net current at each internal node. ",
        "Each internal node has zero net current. ",
    ]);
    let (left, right) = voltages.split_once(" and ")?;
    fn voltage(v: &str) -> &str {
        v.strip_suffix(" volts")
            .or_else(|| v.strip_suffix(" volt"))
            .unwrap_or(v)
    }
    let (a, x) = left.split_once(" to ")?;
    let (b, y) = right.split_once(" to ")?;
    let target = prefix(
        q,
        &[
            "what is the total current leaving ",
            "find the total current leaving ",
        ],
    )?;
    index(&labels, target)?;
    let flow = |i: &str| format!("sum(j in nodes: w({i},j)*(v({i})-v(j)))");
    boundary(
        w,
        &labels,
        [(a, voltage(x)), (b, voltage(y))],
        &format!("{}=0", flow("i")),
        flow(target),
    )
}

fn walk(s: &str) -> Option<Declaration> {
    let (start, body) =
        prefix(s, &["a walk starts at "])?.split_once(" and ends on first hitting ")?;
    let (ends, body) = body.split_once(". ")?;
    let body=prefix(body,&[
        "From each state choose a destination with probability proportional to the listed weights. ",
        "Transition probabilities are proportional to these weights. ",
    ])?;
    let (a, b) = ends.split_once(" or ")?;
    let (edges, ask) = body.rsplit_once(". ")?;
    let (edges, pay) = edges
        .split_once(". Pay ")
        .map_or((edges, None), |(e, p)| (e, Some(p)));
    let mut labels = vec![label(a)?, label(b)?];
    let mut rows = Vec::new();
    for row in edges.split(". ") {
        let (name, arcs) = row.split_once(": ")?;
        if labels.contains(&name) || labels.len() >= 26 {
            return None;
        }
        labels.push(label(name)?);
        rows.push((name, arcs));
    }
    index(&labels, start)?;
    let mut w = vec![vec![0; labels.len()]; labels.len()];
    for (name, arcs) in rows {
        for token in arcs.split(',') {
            let (to, weight) = token.trim().split_once(' ')?;
            edge(&mut w, &labels, name, to, weight)?;
        }
    }
    let (win, lose, discount) = if let Some(pay) = pay {
        if !ask.eq_ignore_ascii_case("Find the expected payout") {
            return None;
        }
        let (factor, result) = pay
            .strip_prefix('(')?
            .split_once(")^N if the walk ends at ")?;
        let discount = factor.parse::<crate::Rational>().ok()?;
        if discount <= crate::Rational::from_integer(0.into())
            || discount > crate::Rational::from_integer(1.into())
        {
            return None;
        }
        let (win, lose) = result
            .strip_suffix(", where N counts all steps including the final one")?
            .split_once(" and zero at ")?;
        (win, lose, discount.to_string())
    } else {
        let win = prefix(
            ask,
            &[
                "find the probability of ending at ",
                "what is the probability of ending at ",
            ],
        )?;
        (win, if win == a { b } else { a }, "1".into())
    };
    if (win, lose) != (a, b) && (win, lose) != (b, a) {
        return None;
    }
    boundary(
        w,
        &labels,
        [(win, "1"), (lose, "0")],
        &format!("sum(j in nodes: w(i,j))*v(i)=({discount})*sum(j in nodes: w(i,j)*v(j))"),
        format!("v({start})"),
    )
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    states::infer(s)
        .or_else(|| circuit(s))
        .or_else(|| walk(s))
        .or_else(|| stationary(s))
        .or_else(|| flow(s))
}

fn stationary(s: &str) -> Option<Declaration> {
    let s = prefix(s, &["on states 1 through "])?;
    let (n, s) = s.split_once(" the transition matrix of a Markov chain is ")?;
    let n = number(n)?;
    if !(2..=32).contains(&n) {
        return None;
    }
    let (data, query) =
        s.split_once(". Two independent copies are each in their stationary distribution. ")?;
    let (scale, entries) = data.split_once(" times ")?;
    let denom = scale.strip_prefix("1/")?.parse::<u32>().ok()?;
    let w: Table = serde_json::from_str(entries).ok()?;
    if denom == 0
        || w.len() != n
        || w.iter().any(|row| {
            row.len() != n
                || row.iter().any(|&v| v < 0 || v > i64::from(denom))
                || row.iter().sum::<i64>() != i64::from(denom)
        })
    {
        return None;
    }
    // With irreducibility, stationarity and total mass determine a
    // unique probability vector. Independence supplies the product law.
    if !(0..n).all(|j| reaches(&w, &[j])) {
        return None;
    }
    let offset = number(prefix(
        query,
        &["what is the probability that their states differ by exactly "],
    )?)?;
    if offset >= n {
        return None;
    }
    let mut d = model(
        w,
        &[],
        &format!("{denom}*v(i)=sum(j in nodes: w(j,i)*v(j))"),
        None,
    )?;
    d.constraints
        .push(Constraint::Formula("sum(j in nodes: v(j))=1".into()));
    d.goal = Goal::Find(if offset == 0 {
        "sum(j in nodes: v(j)^2)".into()
    } else {
        format!("2*sum(j in 1..{}: v(j)*v(j+{offset}))", n - offset)
    });
    Some(d)
}

fn flow(s: &str) -> Option<Declaration> {
    let (vars, rest) =
        prefix(s, &["a network carries nonnegative real flows "])?.split_once(" on arcs ")?;
    let (arcs, rest) = rest.split_once(" respectively. Conserve flow at ")?;
    let (inner, rest) = rest.split_once(". Shared capacities are ")?;
    let (facts, query) = rest.split_once(". ")?;
    let (from, to) = prefix(
        query,
        &[
            "what is the maximum total flow from ",
            "maximize total flow from ",
        ],
    )?
    .split_once(" to ")?;
    let ids = names(vars)?;
    let internal = names(inner)?;
    let edges = arcs
        .split(',')
        .map(|s| arc(s.trim()))
        .collect::<Option<Vec<_>>>()?;
    let endpoints = |x: &&str| edges.iter().any(|(a, b)| a == x || b == x);
    if ids.len() != edges.len()
        || from == to
        || internal.contains(&from)
        || internal.contains(&to)
        || !internal.iter().chain([&from, &to]).all(endpoints)
        || edges
            .iter()
            .flat_map(|&(a, b)| [a, b])
            .any(|v| v != from && v != to && !internal.contains(&v))
    {
        return None;
    }
    let mut d = scalars(&ids, "nonnegative", false);
    let net = |node: &str| {
        let mut balance = "0".to_string();
        for (&x, &(a, b)) in ids.iter().zip(&edges) {
            if a == node {
                balance.push('+');
                balance.push_str(x)
            }
            if b == node {
                balance.push('-');
                balance.push_str(x)
            }
        }
        balance
    };
    for x in internal {
        d.constraints
            .push(Constraint::Formula(format!("{}=0", net(x))));
    }
    conditions(&mut d, facts)?;
    d.goal = Goal::Maximum(net(from));
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn supplied_matrix_uses_exact_indices_and_input_binding() -> Result<()> {
        let request = |expr: &str| {
            Manifest::from_value(
                &json!({"version":1,"given":{"W":{"entries":[[-2,3],[7,4]]}},"goal":{"evaluate":expr}}),
            )
        };
        let m = request("sum(i in 1..2: W(i,1))")?;
        let c = m.discover(goal::DEFAULT_BUDGET)?.certificate().unwrap();
        assert!(c.verify_against(&m, None)?);
        assert!(!c.verify_against(&request("sum(i in 1..2: W(1,i))")?, None)?);
        assert!(matches!(c.proof.answer,goal::Answer::Value{value} if value=="5"));
        for malformed in ["W(0,1)", "W(1,3)", "W(1)", "W(1,1,1)"] {
            assert!(request(malformed)?.compile().is_err())
        }
        Ok(())
    }

    #[test]
    fn reject_unbound_networks_and_invalid_probabilities() -> Result<()> {
        for text in [
            "An undirected electrical network has nodes L,M,R. The edges and conductances are LM 2, ML 4, MR 3. Set L to 2 volts and R to 0. Find the total current leaving L.",
            "An undirected electrical network has nodes L,M,R. The edges and conductances are LR 3. Set L to 2 volts and R to 0. Find the total current leaving L.",
            "A network carries nonnegative real flows x,y on arcs LM, MR respectively. Conserve flow at N. Shared capacities are x<=2, y<=4. Maximize total flow from L to R.",
            "A walk starts at X and ends on first hitting Y or Z. Transition probabilities are proportional to these weights. X: X 1. Find the probability of ending at Y.",
            "A walk starts at X and ends on first hitting Y or Z. Transition probabilities are proportional to these weights. X: P 2, Y 3. Find the probability of ending at Y.",
            "A walk starts at X and ends on first hitting Y or Z. Transition probabilities are proportional to these weights. X: Z 1, Y 2. Pay (1/2)^N if the walk ends at Y and zero at Z, where N excludes the final step. Find the expected payout.",
            "On states 1 through 2 the transition matrix of a Markov chain is 1/2 times [[1,1],[1,2]]. Two independent copies are each in their stationary distribution. What is the probability that their states differ by exactly one?",
            "On states 1 through 2 the transition matrix of a Markov chain is 1/2 times [[2,0],[0,2]]. Two independent copies are each in their stationary distribution. What is the probability that their states differ by exactly one?",
        ]{
            let m=Manifest::Statement{version:1,statement:text.into()};
            let d=m.discover(goal::DEFAULT_BUDGET)?;
            assert!(d.inferred.is_none() && d.certificate().is_none(),"{text}")
        }
        Ok(())
    }
}
