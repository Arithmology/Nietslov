//! Read a single finite sample. Each production consumes its entire phrase.
//! No free-form substring becomes a formula or a coordinate name.
use super::{
    compile, read, Axes, Constraint, Declaration, Domain, Goal, Object, Sampling, Unknown,
};

#[path = "manifest_conditional.rs"]
mod conditional;
#[path = "manifest_named.rs"]
mod named;
#[path = "manifest_population.rs"]
mod population;
#[path = "manifest_words.rs"]
mod words;

struct Sample {
    count: usize,
    domain: Domain,
    sampling: Option<Sampling>,
}

fn integer(s: &str) -> Option<i32> {
    s.parse().ok()
}

pub(super) fn bound(test: &str) -> Option<(&'static str, i32)> {
    let (prefix, op) = [
        ("at most ", "<="),
        ("at least ", ">="),
        ("less than ", "<"),
        ("greater than ", ">"),
        ("exactly ", "="),
        ("", "="),
    ]
    .into_iter()
    .find(|(p, _)| test.starts_with(p))?;
    let value = &test[prefix.len()..];
    Some((
        op,
        integer(value).or_else(|| i32::try_from(read::number(value)?).ok())?,
    ))
}

fn interval(s: &str) -> Option<(i32, i32)> {
    let (a, b) = s.split_once(" through ")?;
    let (lo, hi) = (integer(a)?, integer(b)?);
    (lo <= hi).then_some((lo, hi))
}

fn range((lo, hi): (i32, i32)) -> Domain {
    Domain::Named(format!("{lo}..{hi}"))
}

// Only consecutive increasing runs have an implicit interior. Explicit
// members must be unique, since sampling duplicate tickets has different odds.
pub(super) fn set(s: &str) -> Option<Domain> {
    let items = s.split(',').map(str::trim).collect::<Vec<_>>();
    match items.as_slice() {
        [first, "...", last] | [first, _, "...", last] => {
            let (lo, hi) = (integer(first)?, integer(last)?);
            if lo >= hi
                || (items.len() == 4 && (integer(items[1])? != lo.checked_add(1)? || hi <= lo + 1))
            {
                return None;
            }
            Some(range((lo, hi)))
        }
        _ => {
            let mut xs = items
                .iter()
                .map(|x| integer(x).map(i64::from))
                .collect::<Option<Vec<_>>>()?;
            xs.sort_unstable();
            (!xs.windows(2).any(|p| p[0] == p[1])).then_some(Domain::Values(xs))
        }
    }
}

impl Sample {
    fn declaration(self, constraints: Vec<Constraint>, goal: Goal) -> Declaration {
        let v = Object::Function {
            from: Axes::One(format!("1..{}", self.count)),
            to: self.domain,
            sampling: self.sampling,
        };
        Declaration {
            version: 1,
            statement: None,
            given: Default::default(),
            unknowns: [("x".into(), Unknown::Object(v))].into(),
            constraints,
            goal,
        }
    }

    // Keep an already total predicate unchanged, including its proof
    // text. Without replacement, the smallest sum uses the first k
    // labels. A negative product needs an odd number of negative labels
    // and no zero. Explicit subset labels are sorted by set().
    fn can_be_negative(&self, kind: &str) -> bool {
        let k = self.count as i64;
        let (negative, positive, least_sum) = match &self.domain {
            Domain::Named(range) => {
                if !range.starts_with('-') {
                    return false;
                }
                let Some((lo, hi)) = range
                    .split_once("..")
                    .and_then(|(a, b)| Some((integer(a)?, integer(b)?)))
                else {
                    return true;
                };
                let (lo, hi) = (i64::from(lo), i64::from(hi));
                if self.sampling.is_none() {
                    (k, if hi > 0 { k } else { 0 }, k * lo)
                } else {
                    ((hi + 1).min(0) - lo, hi.max(0), k * lo + k * (k - 1) / 2)
                }
            }
            Domain::Values(xs) => (
                xs.partition_point(|&x| x < 0) as i64,
                (xs.len() - xs.partition_point(|&x| x <= 0)) as i64,
                xs.iter().take(self.count).sum(),
            ),
        };
        match kind {
            "sum" => least_sum < 0,
            "max" => negative >= k,
            "product" => {
                let smallest = (k - positive).max(1);
                (smallest | 1) <= negative.min(k)
            }
            _ => negative > 0,
        }
    }

    fn statistic(&self, s: &str) -> Option<String> {
        self.expression(s, None)
    }

    fn expression(&self, s: &str, residue: Option<(i32, i32)>) -> Option<String> {
        let kind = match s.strip_prefix("the ").unwrap_or(s) {
            "sum" => "sum",
            "product" => "product",
            "maximum" | "largest value" | "largest roll" => "max",
            "minimum" | "smallest value" | "smallest roll" => "min",
            _ => return None,
        };
        let mut x = if matches!(kind, "sum" | "product") {
            format!("{kind}(i in 1..{}: x(i))", self.count)
        } else {
            let args = (1..=self.count)
                .map(|i| format!("x({i})"))
                .collect::<Vec<_>>();
            format!("{kind}({})", args.join(","))
        };
        // Divisibility is invariant under negation, as are both residues
        // modulo two. Never reflect a general remainder.
        if let Some((divisor, remainder)) = residue {
            if !(0..divisor).contains(&remainder) {
                return None;
            }
            if (remainder == 0 || divisor == 2) && self.can_be_negative(kind) {
                x = format!("abs({x})")
            }
            x = format!("mod({x},{divisor})={remainder}");
        }
        Some(x)
    }

    fn event(&self, s: &str) -> Option<String> {
        match s {
            "their values are distinct"
            | "the entries are distinct"
            | "the entries are pairwise distinct" => return Some("all_different(x)".into()),
            "have an odd sum" | "an odd sum" => return self.expression("sum", Some((2, 1))),
            "have an even sum" | "an even sum" => return self.expression("sum", Some((2, 0))),
            _ => {}
        }
        if let Some(test) = s.strip_prefix("largest member minus smallest member ") {
            let (op, k) = bound(test)?;
            return Some(format!(
                "({}-{}){op}{k}",
                self.statistic("maximum")?,
                self.statistic("minimum")?
            ));
        }
        if let Some(value) = s.strip_prefix("sum to ") {
            return Some(format!("{}={}", self.statistic("sum")?, integer(value)?));
        }
        let s = s
            .strip_prefix("their ")
            .or_else(|| s.strip_prefix("have a "))
            .unwrap_or(s);
        if let Some((stat, n)) = s.split_once(" divisible by ") {
            return self.expression(
                stat.strip_suffix(" is").unwrap_or(stat),
                Some((integer(n)?, 0)),
            );
        }
        let (stat, test) = s.split_once(" is ").or_else(|| {
            s.split_once(' ')
                .filter(|(_, r)| r.starts_with("at least ") || r.starts_with("at most "))
        })?;
        if let Some((residue, divisor)) = test.split_once(" modulo ") {
            return self.expression(stat, Some((integer(divisor)?, integer(residue)?)));
        }
        match test {
            "even" => self.expression(stat, Some((2, 0))),
            "odd" => self.expression(stat, Some((2, 1))),
            _ => {
                let x = self.statistic(stat)?;
                let (op, k) = bound(test)?;
                Some(format!("{x}{op}{k}"))
            }
        }
    }

    fn filters(&self, s: &str) -> Option<Vec<Constraint>> {
        // Min and max name every position. Bound the total text before
        // repeated comparisons can expand a short head many times.
        let mut remaining = super::MAX_BYTES;
        s.split(" and ")
            .flat_map(|x| x.split(" with "))
            .map(|item| {
                let condition = read::prefix(item, &["contain ", "have "]).unwrap_or(item);
                // Pick enumerates increasing indices. set() orders the distinct
                // values, so the middle index is also the middle value.
                if condition == "no three distinct members in arithmetic progression"
                    && matches!(self.sampling, Some(Sampling::Pick))
                {
                    let axis = format!("1..{}", self.count);
                    return Some(Constraint::Each {
                        forall: [
                            ("i".into(), axis.clone()),
                            ("j".into(), axis.clone()),
                            ("k".into(), axis),
                        ]
                        .into(),
                        filter: Some("i<j & j<k".into()),
                        require: "x(i)+x(k)!=2*x(j)".into(),
                    });
                }
                if matches!(
                    condition,
                    "no two consecutive integers" | "no two consecutive elements"
                ) {
                    if !matches!(self.sampling, Some(Sampling::Pick))
                        || (condition.ends_with("elements")
                            && matches!(self.domain, Domain::Values(_)))
                    {
                        return None;
                    }
                    let axis = format!("1..{}", self.count);
                    Some(Constraint::Each {
                        forall: [("i".into(), axis.clone()), ("j".into(), axis)].into(),
                        filter: Some("i<j".into()),
                        require: "abs(x(i)-x(j))!=1".into(),
                    })
                } else {
                    let test = self
                        .event(item)
                        .or_else(|| self.event(item.strip_prefix("have ")?))?;
                    remaining = remaining.checked_sub(test.len())?;
                    Some(Constraint::Formula(test))
                }
            })
            .collect()
    }
}

fn subset(s: &str) -> Option<(Sample, &str)> {
    let (k, rest) = s.split_once("-element subsets of {")?;
    let count = read::number(k)?;
    let (members, predicate) = rest.split_once("} ")?;
    if !(1..=compile::AXES).contains(&count) {
        return None;
    }
    Some((
        Sample {
            count,
            domain: set(members)?,
            sampling: Some(Sampling::Pick),
        },
        predicate,
    ))
}

fn replacement(how: &str) -> Option<Option<Sampling>> {
    match how {
        "with replacement" => Some(None),
        "without replacement" => Some(Some(Sampling::Draw)),
        _ => None,
    }
}

fn sample(head: &str) -> Option<Sample> {
    let draw = head.strip_prefix("draw ");
    let (n, body) = draw.unwrap_or(head).split_once(' ')?;
    let count = read::number(n)?;
    if !(1..=compile::AXES).contains(&count) {
        return None;
    }
    let mut sampling = None;
    let domain = if draw.is_some() {
        let (how, span) = body
            .strip_prefix("integers uniformly ")?
            .split_once(" from ")?;
        sampling = replacement(how)?;
        range(interval(span)?)
    } else if let Some(span) = body.strip_prefix("labeled registers each contain an integer from ")
    {
        range(interval(span)?)
    } else {
        let independent = body.strip_prefix("independent ");
        let (faces, tail) = independent
            .unwrap_or(body)
            .strip_prefix("fair ")?
            .split_once("-sided dice")?;
        let faces = i32::try_from(read::number(faces)?).ok()?;
        if faces < 2 {
            return None;
        }
        let labels = match tail {
            " are independent" if independent.is_none() => (1, faces),
            "" if independent.is_some() => (1, faces),
            _ if independent.is_some() => interval(tail.strip_prefix(" are labeled ")?)?,
            _ => return None,
        };
        if labels.1.abs_diff(labels.0) != faces as u32 - 1 {
            return None;
        }
        range(labels)
    };
    Some(Sample {
        count,
        domain,
        sampling,
    })
}

pub(super) fn infer(text: &str) -> Option<Declaration> {
    let body = text.trim();
    let first = body.split_ascii_whitespace().next()?;
    if !["for", "a", "each"]
        .iter()
        .any(|w| first.eq_ignore_ascii_case(w))
        && !first.eq_ignore_ascii_case("how")
        && !first.eq_ignore_ascii_case("draw")
        && !first.eq_ignore_ascii_case("place")
        && !first.eq_ignore_ascii_case("choose")
        && !first.eq_ignore_ascii_case("an")
        && read::number(first).is_none()
    {
        return None;
    }
    let normalized = if body.contains('…') {
        read::normalize(&body.replace('…', "..."))?
    } else {
        read::normalize(body)?
    };
    if let Some(d) = conditional::infer(&normalized) {
        return Some(d);
    }
    let lower = normalized.to_ascii_lowercase();
    if let Some(s) = lower.strip_prefix("how many ") {
        let Some((sample, predicate)) = subset(s) else {
            return words::count(s);
        };
        let facts = sample.filters(&predicate.replace(", and ", " and ").replace(", ", " and "))?;
        return Some(sample.declaration(facts, Goal::Count("x".into())));
    }
    let (head, rest) = lower.split_once(". ")?;
    let Some(sample) = sample(head) else {
        // Keep the case of sorted labels and their later references.
        let (original, query) = normalized.split_once(". ")?;
        if let Some(labels) = read::prefix(original, &["a bag contains "]) {
            return population::matching(labels, rest);
        }
        return population::infer(head, query)
            .or_else(|| words::infer(head, rest))
            .or_else(|| named::infer(original, query));
    };
    if head.contains(" labeled registers ") {
        let facts =
            sample.filters(rest.strip_suffix(". how many register settings are possible")?)?;
        return Some(sample.declaration(facts, Goal::Count("x".into())));
    }
    let (facts, ask) = if let Some(s) = rest.strip_prefix("given that ") {
        let (condition, ask) = s.split_once(", ")?;
        (sample.filters(condition)?, ask)
    } else {
        (vec![], rest)
    };
    let ask = ask.strip_prefix("what is the ")?;
    let goal = if let Some(event) = ask.strip_prefix("probability that ") {
        Goal::Probability(sample.event(event)?)
    } else {
        let x = ask.strip_prefix("expected ")?;
        Goal::Expectation(sample.statistic(x.strip_prefix("value of ").unwrap_or(x))?)
    };
    Some(sample.declaration(facts, goal))
}
