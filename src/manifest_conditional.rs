//! Read observations on named finite samples. Position labels are
//! bound once. Removing a member changes every threshold it affects.
use super::{
    bound, integer, interval,
    named::position,
    range,
    read::{names, number, prefix},
    Constraint::Formula,
    Declaration, Domain, Goal, Sample, Sampling,
};
use crate::{manifest::Unknown, Rational};
use num_traits::ToPrimitive;

fn sample(n: usize, domain: Domain) -> Sample {
    Sample {
        count: n,
        domain,
        sampling: None,
    }
}
fn single(s: &str) -> Option<&str> {
    let [id]: [&str; 1] = names(s)?.try_into().ok()?;
    Some(id)
}
fn coords(n: usize) -> Vec<String> {
    (1..=n).map(|i| format!("x({i})")).collect()
}

fn dice(s: &str) -> Option<Declaration> {
    let (n, s) = s.split_once(" fair ")?;
    let (faces, s) = s.split_once("-sided dice show ")?;
    let (ids, s) = s.split_once(". Their product is divisible by ")?;
    let (k, s) = s.split_once(" and the largest minus the smallest is ")?;
    let width=s.strip_suffix(". What is the conditional probability that some partition into two pairs has equal pair sums")?;
    let (n, faces, k, width) = (number(n)?, number(faces)?, number(k)?, number(width)?);
    if n != 4 || names(ids)?.len() != n || !(2..=1024).contains(&faces) || k == 0 {
        return None;
    }
    let v = coords(n);
    let list = v.join(",");
    let facts = vec![
        Formula(format!("mod({},{k})=0", v.join("*"))),
        Formula(format!("max({list})-min({list})={width}")),
    ];
    // Choose the first die's partner. Each unordered partition occurs once.
    let pairs = (1..n)
        .map(|j| {
            let others = (1..n)
                .filter(|i| *i != j)
                .map(|i| v[i].as_str())
                .collect::<Vec<_>>()
                .join("+");
            format!("{}+{}={others}", v[0], v[j])
        })
        .collect::<Vec<_>>();
    Some(
        sample(n, range((1, faces as i32)))
            .declaration(facts, Goal::Probability(pairs.join(" | "))),
    )
}

fn spins(s: &str) -> Option<Declaration> {
    let (list, s) = prefix(s, &["place independent uniform spins "])?.split_once(" in {")?;
    let (values, s) = s.split_once("} at the vertices of a cube. The interaction score is ")?;
    let (score, s) = s.split_once(". Given that this score is ")?;
    let (limit, s) = s.split_once(" and the sum of all spins is between ")?;
    let (lo, s) = s.split_once(" and ")?;
    let (hi, target) = s.split_once(" inclusive, find the conditional mean of ")?;
    let ids = names(list)?;
    if ids.len() != 8 {
        return None;
    }
    let (op, k) = bound(limit)?;
    let total = coords(ids.len()).join("+");
    let facts = vec![
        Formula(format!("{}{op}{k}", position(&ids, score)?)),
        Formula(format!("{total}>={}", integer(lo)?)),
        Formula(format!("{total}<={}", integer(hi)?)),
    ];
    Some(
        sample(ids.len(), super::set(values)?)
            .declaration(facts, Goal::Expectation(position(&ids, target)?)),
    )
}

fn currents(s: &str) -> Option<Declaration> {
    let (pairs,s)=prefix(s,&["each of the four sides of a square has two signed currents, one in each direction. The clockwise and counterclockwise pairs in cyclic order are ("])?.split_once("). Choose uniformly from assignments in {-1,0,1}^8 with equal net clockwise current on every side, exactly ")?;
    let (n, s) = s.split_once(" nonzero currents and ")?;
    let (filter, expr) = s.split_once(". Find the expectation of ")?;
    let mut ids = Vec::new();
    for pair in pairs.split("),(") {
        let ab = names(pair)?;
        if ab.len() != 2 || ab.iter().any(|x| ids.contains(x)) {
            return None;
        }
        ids.extend(ab);
    }
    if ids.len() != 8 {
        return None;
    }
    let v = coords(ids.len());
    let flows = v
        .chunks_exact(2)
        .map(|p| format!("{}-{}", p[0], p[1]))
        .collect::<Vec<_>>();
    let mut facts = flows
        .windows(2)
        .map(|x| Formula(format!("{}={}", x[0], x[1])))
        .collect::<Vec<_>>();
    // On {-1,0,1} the square is exactly the nonzero indicator.
    let total = v
        .iter()
        .map(|x| format!("{x}^2"))
        .collect::<Vec<_>>()
        .join("+");
    facts.push(Formula(format!("{total}={}", number(n)?)));
    facts.push(Formula(position(&ids, filter)?));
    Some(
        sample(ids.len(), range((-1, 1)))
            .declaration(facts, Goal::Expectation(position(&ids, expr)?)),
    )
}

fn binomials(s: &str) -> Option<Declaration> {
    let (bounds, s) = prefix(s, &["for every pair of indices "])?.split_once(" with gcd(")?;
    let (lo, rest) = bounds.split_once("<=")?;
    let (ids, hi) = rest.split_once("<=")?;
    let (a, b) = ids.split_once('<')?;
    if single(a)? == single(b)? {
        return None;
    }
    let (lo, hi) = (integer(lo)?, integer(hi)?);
    let s = s.strip_prefix(&format!(
        "{a},{b})=1, take the greatest common divisor of the two binomial coefficients C("
    ))?;
    let (n, s) = s.split_once(',')?;
    let n = integer(n)?;
    if lo < 0
        || lo >= hi
        || hi > n
        || s != format!("{a}) and C({n},{b}). What is the sum of those greatest common divisors")
    {
        return None;
    }
    Some(
        Sample {
            count: 2,
            domain: range((lo, hi)),
            sampling: Some(Sampling::Pick),
        }
        .declaration(
            vec![Formula("gcd(x(1),x(2))=1".into())],
            Goal::Sum(format!("gcd(choose({n},x(1)),choose({n},x(2)))")),
        ),
    )
}

// An integer ticket for each unit of prior mass supplies exact independent
// weights. Never divide by the likelihood of an impossible observation.
fn hidden(s: &str) -> Option<Declaration> {
    let (h, s) = prefix(s, &["a hidden gain "])?.split_once(" equals ")?;
    let h = single(h)?;
    let (prior, s) = s.split_once(". Independently sample ")?;
    let (a, b) = prior.split_once(" and ")?;
    let atom = |text: &str| {
        let (x, p) = text.split_once(" with probability ")?;
        Some((x.parse::<i64>().ok()?, p.parse::<Rational>().ok()?))
    };
    let ((a, p), (b, q)) = (atom(a)?, atom(b)?);
    if a == b || &p + &q != Rational::from_integer(1.into()) {
        return None;
    }
    let n = p.denom().to_usize()?;
    let k = p.numer().to_usize()?;
    if k == 0 || k >= n || n > super::compile::VALUES {
        return None;
    }
    let (vars, s) = s.split_once(" in order without replacement from ")?;
    let (span, s) = s.split_once(" uniformly. The sensor reports ")?;
    let (reports, s) = s.split_once(". Given ")?;
    let (observations, ask) = s.split_once(", what is the posterior probability that ")?;
    let target = ask
        .strip_prefix(h)?
        .strip_prefix('=')?
        .parse::<i64>()
        .ok()?;
    let mut ids = names(vars)?;
    if ids.contains(&h) {
        return None;
    }
    let count = ids.len();
    ids.push(h);
    let mut labels = vec![];
    let mut expressions = vec![];
    for report in reports.split(", ") {
        let (name, expr) = report.split_once('=')?;
        let name = single(name)?;
        if ids.contains(&name) || labels.contains(&name) {
            return None;
        }
        labels.push(name);
        let expr = super::named::bind(&ids, expr, |i| {
            if i == count {
                "gain".to_string()
            } else {
                format!("x({})", i + 1)
            }
        })?;
        expressions.push(format!("({expr})"));
    }
    let bind = |x: &str| super::named::bind(&labels, x, |i| expressions[i].clone());
    let mut facts = vec![];
    for observation in observations.split(", ") {
        let t = observation.strip_prefix("and ").unwrap_or(observation);
        let test = if let Some((x, k)) = t.split_once(" divisible by ") {
            let k = number(k)?;
            if k == 0 {
                return None;
            }
            format!("mod({},{k})=0", bind(x)?)
        } else if let Some((x, k)) = t.split_once(" at least ") {
            format!("{}>={}", bind(x)?, integer(k)?)
        } else {
            bind(t)?
        };
        facts.push(Formula(test));
    }
    let mut d = Sample {
        count,
        domain: range(interval(span)?),
        sampling: Some(Sampling::Draw),
    }
    .declaration(facts, Goal::Probability(format!("gain={target}")));
    let mut tickets = vec![a; k];
    tickets.resize(n, b);
    d.unknowns
        .insert("gain".into(), Unknown::Scalar(Domain::Values(tickets)));
    Some(d)
}

// The same family of quota inequalities defines passage and each
// counterfactual. Project the member out of every applicable inequality.
fn voters(s: &str) -> Option<Declaration> {
    let (n, s) = s.split_once(" voters have weights ")?;
    let n = number(n)?;
    if !(2..=64).contains(&n) {
        return None;
    }
    let (values, s) = s.split_once(". A coalition passes if its weight is at least ")?;
    let weights = values
        .split(',')
        .map(|x| number(x.trim()))
        .collect::<Option<Vec<_>>>()?;
    if weights.len() != n {
        return None;
    }
    let (total, s) = s.split_once(", it contains ")?;
    let (groups,s)=s.split_once(". All coalitions are equally likely. Given that a coalition passes, what is the probability that voters ")?;
    let (a,b)=s.strip_suffix(" are both individually critical, meaning removing either one alone makes the coalition fail")?.split_once(" and ")?;
    let (a, b) = (number(a)?, number(b)?);
    if a == b || !(1..=n).contains(&a) || !(1..=n).contains(&b) {
        return None;
    }
    let mut tests = vec![(weights, number(total)?)];
    for g in groups.split(" and ") {
        let (k, g) = g.strip_prefix("at least ")?.split_once(" of the ")?;
        let (side, width) = g.split_once(' ')?;
        let width = number(width.strip_suffix(" voters").unwrap_or(width))?;
        if !(1..=n).contains(&width) {
            return None;
        }
        let start = match side {
            "first" => 0,
            "last" => n - width,
            _ => return None,
        };
        let mut w = vec![0; n];
        w[start..start + width].fill(1);
        tests.push((w, number(k)?));
    }
    let inequalities = |removed: usize| {
        tests
            .iter()
            .filter(|(w, _)| removed == 0 || w[removed - 1] > 0)
            .map(|(w, k)| {
                let parts = w
                    .iter()
                    .enumerate()
                    .filter(|(i, x)| i + 1 != removed && **x > 0)
                    .map(|(i, x)| format!("{x}*x({})", i + 1))
                    .collect::<Vec<_>>();
                let lhs = if parts.is_empty() {
                    "0".into()
                } else {
                    parts.join("+")
                };
                let op = if removed == 0 { ">=" } else { "<" };
                format!("{lhs}{op}{k}")
            })
            .collect::<Vec<_>>()
    };
    let mut critical = vec![];
    for i in [a, b] {
        let failed = inequalities(i);
        if failed.is_empty() {
            return None;
        }
        critical.push(format!("x({i})=1 & ({})", failed.join(" | ")));
    }
    Some(sample(n, range((0, 1))).declaration(
        inequalities(0).into_iter().map(Formula).collect(),
        Goal::Probability(critical.join(" & ")),
    ))
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    dice(s)
        .or_else(|| spins(s))
        .or_else(|| currents(s))
        .or_else(|| binomials(s))
        .or_else(|| hidden(s))
        .or_else(|| voters(s))
}
