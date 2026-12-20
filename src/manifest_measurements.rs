//! Coordinate measurements share their dimensions, scalar names and
//! vector labels. Resolve a linear combination before taking its norm.
use super::*;
use crate::Rational;

fn label(s: &str) -> Option<&str> {
    (s.len() == 1 && s.as_bytes()[0].is_ascii_alphabetic()).then_some(s)
}

fn list(s: &str) -> impl Iterator<Item = &str> {
    s.split(',').flat_map(|x| x.split(" and ")).map(str::trim)
}

fn values(s: &str) -> Option<Vec<Rational>> {
    list(s).map(|x| x.parse().ok()).collect()
}

struct Columns<'a> {
    columns: Names<Vec<&'a str>>,
    d: Declaration,
    width: usize,
}

impl<'a> Columns<'a> {
    fn parse(s: &'a str) -> Option<Self> {
        let mut columns = Names::new();
        let mut d = scalars(&[], "real", false);
        for item in goal::parts(s, ',')
            .ok()?
            .into_iter()
            .flat_map(|x| x.split(" and "))
        {
            let (id, tuple) = item.trim().split_once('=')?;
            let xs = tuple
                .strip_prefix('(')?
                .strip_suffix(')')?
                .split(',')
                .map(str::trim)
                .collect::<Vec<_>>();
            if !(2..=32).contains(&xs.len()) {
                return None;
            }
            for &x in &xs {
                if x.parse::<i64>().is_err() {
                    d.unknowns.insert(
                        label(x)?.into(),
                        Unknown::Scalar(Domain::Named("real".into())),
                    );
                }
            }
            if columns.insert(label(id)?.to_string(), xs).is_some() {
                return None;
            }
        }
        let width = columns.first()?.1.len();
        if columns.len() > 32
            || columns
                .iter()
                .any(|(name, col)| col.len() != width || d.unknowns.contains_key(name))
        {
            return None;
        }
        Some(Self { columns, d, width })
    }

    fn combination(&self, s: &str) -> Option<Vec<String>> {
        let mut out = vec![String::new(); self.width];
        for (negative, term) in euclidean::signed(s)? {
            let (factor, id) = term.split_at_checked(term.len().checked_sub(1)?)?;
            let col = self.columns.get(id)?;
            let factor = if factor.is_empty() {
                String::new()
            } else {
                format!(
                    "{}*",
                    factor
                        .strip_suffix('*')
                        .unwrap_or(factor)
                        .parse::<u32>()
                        .ok()?
                )
            };
            for (expr, x) in out.iter_mut().zip(col) {
                if negative {
                    expr.push('-')
                } else if !expr.is_empty() {
                    expr.push('+')
                }
                expr.push_str(&format!("{factor}({x})"));
            }
        }
        Some(out)
    }

    fn vector(&self, id: &str) -> Option<String> {
        Some(format!("({})", self.columns.get(id)?.join(",")))
    }

    fn eq(&mut self, expr: &str, value: &Rational) {
        self.d
            .constraints
            .push(Constraint::Formula(format!("{expr}={value}")));
    }

    fn measures(&mut self, data: &str, stat: &str) -> Option<()> {
        let ys = values(data)?;
        if self.columns.len() != ys.len() {
            return None;
        }
        for (xs, y) in self.columns.values().zip(ys) {
            let t = xs.join(",");
            let expr = match stat {
                "total" => format!("sum({t})"),
                "norm" => format!("norm2(({t}))"),
                _ => return None,
            };
            self.d
                .constraints
                .push(Constraint::Formula(format!("{expr}={y}")));
        }
        Some(())
    }
}

fn data(s: &str) -> Option<Declaration> {
    let (cols, s) =
        prefix(s, &["two real data vectors "])?.split_once(" have coordinate totals ")?;
    let mut m = Columns::parse(cols)?;
    let [a, b]: [String; 2] = m
        .columns
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .try_into()
        .ok()?;
    let (totals, s) = s.split_once(", squared norms ")?;
    let (norms, s) = s.split_once(" and dot product ")?;
    let (dot, s) = s.split_once(". Concatenate ")?;
    m.measures(totals, "total")?;
    m.measures(norms, "norm")?;
    m.eq(
        &format!("dot({},{})", m.vector(&a)?, m.vector(&b)?),
        &dot.parse().ok()?,
    );
    let (entries, ask) = s.split_once(". ")?;
    let mut xs = Vec::new();
    for term in entries.split(" with ") {
        let (n, expr) = prefix(term, &["the "])?.split_once(" entries of ")?;
        if number(n)? != m.width || xs.len() >= 64 {
            return None;
        }
        xs.extend(m.combination(expr)?);
    }
    let (goal, what) = objective(ask)?;
    let (kind, rest) = what.split_once(" variance of these ")?;
    let (total, denom) = rest.split_once(" numbers, using denominator ")?;
    if number(total)? != xs.len() {
        return None;
    }
    let operator = match kind {
        "sample" if number(denom)? == xs.len() - 1 => "svar",
        "population" if number(denom)? == xs.len() => "pvar",
        _ => return None,
    };
    m.d.goal = goal(format!("{operator}({})", xs.join(",")));
    Some(m.d)
}

fn matrix(s: &str) -> Option<Declaration> {
    let (shape, s) = prefix(s, &["a "])?.split_once(" real matrix has columns ")?;
    let (r, c) = shape.split_once(" by ")?;
    let (cols, s) = s.split_once(". Their squared lengths are ")?;
    let mut m = Columns::parse(cols)?;
    if number(r)? != m.width || number(c)? != m.columns.len() || m.width != m.columns.len() {
        return None;
    }
    let (lengths, s) = s.split_once(" respectively, and the squared lengths of ")?;
    m.measures(lengths, "norm")?;
    let (diffs, s) = s.split_once(" are ")?;
    let (data, ask) = s.split_once(". ")?;
    let ys = values(data)?;
    let exprs = list(diffs).collect::<Vec<_>>();
    if exprs.len() != ys.len() {
        return None;
    }
    for (expr, y) in exprs.into_iter().zip(ys) {
        m.eq(&format!("norm2(({}))", m.combination(expr)?.join(",")), &y);
    }
    let entries = (0..m.width)
        .map(|i| {
            m.columns
                .values()
                .map(|col| {
                    col[i]
                        .parse::<i64>()
                        .map(Entry::Integer)
                        .unwrap_or_else(|_| Entry::Symbol(col[i].to_owned()))
                })
                .collect()
        })
        .collect();
    m.d.given.insert("matrix".into(), Given::Matrix { entries });
    let (goal, what) = objective(ask)?;
    m.d.goal = goal(
        match what {
            "square of the determinant of this matrix" => "det(matrix)^2",
            "determinant of this matrix" => "det(matrix)",
            _ => return None,
        }
        .into(),
    );
    Some(m.d)
}

fn loadings(s: &str) -> Option<Declaration> {
    let (count, s) = s.split_once(" measurements have planar real factor loadings ")?;
    let (cols, s) = s.split_once(" with ")?;
    let mut m = Columns::parse(cols)?;
    if m.width != 2 || number(count)? != m.columns.len() {
        return None;
    }
    let (positive, s) =
        s.split_once(" positive. Their cross covariances are the corresponding dot products. ")?;
    for v in names(positive)? {
        *m.d.unknowns.get_mut(v)? = Unknown::Scalar(Domain::Named("positive".into()));
    }
    let (name, s) = prefix(s, &["the signal variance of "])?.split_once(" is ")?;
    let (value, s) = s.split_once(". In order ")?;
    m.eq(&format!("norm2({})", m.vector(name)?), &value.parse().ok()?);
    let (pairs, s) = s.split_once(" the cross covariances are ")?;
    let (data, ask) = s.split_once(". ")?;
    let pairs = list(pairs).collect::<Vec<_>>();
    let ys = values(data)?;
    if pairs.len() != ys.len() {
        return None;
    }
    for (pair, y) in pairs.into_iter().zip(ys) {
        let (a, b) = pair.split_at_checked(1)?;
        if a == b {
            return None;
        }
        m.eq(&format!("dot({},{})", m.vector(a)?, m.vector(b)?), &y);
    }
    let (goal, what) = objective(ask)?;
    let expr = prefix(what, &["signal variance of "])?
        .strip_suffix(", meaning its squared loading norm")?;
    m.d.goal = goal(format!("norm2(({}))", m.combination(expr)?.join(",")));
    Some(m.d)
}

#[path = "manifest_lags.rs"]
mod lags;
pub(super) fn subscripted(text: &str) -> Option<Declaration> {
    if text.len() > 4096 {
        return None;
    }
    lags::laurent(text.trim().trim_end_matches(['.', '?']))
}
pub(super) fn infer(s: &str) -> Option<Declaration> {
    data(s)
        .or_else(|| matrix(s))
        .or_else(|| loadings(s))
        .or_else(|| lags::infer(s))
}
