//! Linear observations on exact polynomials. Project onto one power or
//! integrate termwise, leaving the other scalar coordinates symbolic.
use super::*;
use crate::Rational as Q;
use num_traits::{One, Zero};

/// The work that all folded terms of a request share.
const FOLDING: usize = 1 << 18;
/// A partial total with more bits is too long to become readable.
const TOTAL_BITS: u64 = 1 << 16;

pub(super) fn needed(d: &Declaration) -> bool {
    let uses = |s: &str| {
        s.match_indices('(').any(|(i, _)| {
            let id = s[..i]
                .trim_end()
                .rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or_default();
            matches!(id, "integral" | "coefficient")
                && !d.unknowns.contains_key(id)
                && !d.given.contains_key(id)
        })
    };
    d.definitions.values().any(|e| uses(&e.value))
        || d.constraints.iter().any(|c| match c {
            Constraint::Formula(s) | Constraint::Each { require: s, .. } => uses(s),
        })
        || matches!(&d.goal,Goal::Minimum(s)|Goal::Maximum(s)|Goal::Find(s) if uses(s))
}

enum Observation {
    Coefficient(usize),
    Integral(Q, Q),
}

impl Observation {
    fn weight(&self, k: usize) -> Result<Q> {
        if k > 128 {
            return Err(LIMIT.into());
        }
        Ok(match self {
            Self::Coefficient(j) => {
                if *j == k {
                    Q::one()
                } else {
                    Q::zero()
                }
            }
            Self::Integral(a, b) => {
                let n = k as i32 + 1;
                (b.pow(n) - a.pow(n)) / crate::Int::from(n)
            }
        })
    }
}

impl Compiler {
    // A standalone definite integral has a direct calculus proof. Keep
    // its integrand and limits visible in the proof request.
    pub(super) fn definite(&mut self, s: &str) -> Result<Option<String>> {
        let Some(t) = s
            .trim()
            .strip_prefix("integral")
            .map(str::trim_start)
            .filter(|t| t.starts_with('('))
        else {
            return Ok(None);
        };
        let (body, rest) = call(t)?;
        if !rest.is_empty() {
            return Ok(None);
        }
        let args = goal::parts(body, ',')?;
        let [expr, x, a, b] = args.as_slice() else {
            return Ok(None);
        };
        let x = x.trim();
        if x.len() != 1 || !self.names.is_empty() {
            return Ok(None);
        }
        self.bind(x)?;
        let endpoint = |s: &str| {
            s.trim()
                .parse::<Q>()
                .map_err(|_| "expected rational endpoint")
        };
        let (a, b) = (endpoint(a)?, endpoint(b)?);
        self.numbers.insert(x.into(), x.into());
        let expr = self.expr(expr, 1)?;
        self.numbers.shift_remove(x);
        Ok(Some(format!("Integrate {expr} d{x} from {a} to {b}")))
    }

    // The expression reader holds few atoms. A longer sum keeps its index,
    // so that its closed formula can be proved. Otherwise fold the terms.
    pub(super) fn evaluation(&mut self, s: &str) -> Result<String> {
        let (indices, sets) = (self.indices.len(), self.sets.len());
        let spent = (self.visits, self.bytes);
        let read = |c: &mut Self| c.expr(s, 0).map(|e| format!("Evaluate {e}"));
        let expanded = read(self);
        let long = match &expanded {
            Ok(text) => self.readable(text).is_err_and(|e| e == goal::LIMIT),
            Err(e) => e == LIMIT,
        };
        if !long {
            return expanded;
        }
        // A failed expansion leaves its bindings behind.
        self.indices.truncate(indices);
        self.sets.truncate(sets);
        (self.visits, self.bytes) = spent;
        if let Some(text) = self.indexed(s) {
            return Ok(text);
        }
        self.fold = true;
        self.folding = FOLDING;
        let folded = read(self).ok().filter(|text| self.readable(text).is_ok());
        folded.map_or(expanded, Ok)
    }

    fn readable(&self, request: &str) -> Result<()> {
        goal::readable(&self.mapped(request.into()))
    }

    fn indexed(&mut self, s: &str) -> Option<String> {
        if !self.maps.is_empty() {
            return None;
        }
        let (body, "") = call(s.trim().strip_prefix("sum")?.trim_start()).ok()? else {
            return None;
        };
        let (head, term) = body.split_once(':')?;
        let (x, domain) = head.split_once(" in ")?;
        let (x, domain) = (x.trim(), self.domain(domain.trim()).ok()?);
        let (a, b) = domain.split_once("..")?;
        let (a, b) = (a.parse::<i64>().ok()?, b.parse::<i64>().ok()?);
        self.bind(x).ok()?;
        let index = if x.len() == 1 { x } else { "i" };
        // The endpoints are natural numbers. A shift removes a sign.
        let shift = a.min(0);
        let value = if shift == 0 {
            index.into()
        } else {
            format!("{index}{shift}")
        };
        self.numbers.insert(x.into(), value);
        let term = self.expr(term, 1);
        self.numbers.shift_remove(x);
        let term = term.ok()?;
        let (terms, _) = goal::polynomial_terms(&term, &[index.into()]).ok()?;
        let (a, b) = (a - shift, b.checked_sub(shift)?);
        let text = format!("Sum {term} for {index}={a}..{b}");
        let short = terms.iter().all(|(m, _)| m[0] <= 12);
        (short && goal::readable(&text).is_ok()).then_some(text)
    }

    // Exact arithmetic on the terms of a long closed sum or product. All
    // terms of a request share their work. Pairs combine in a balanced tree,
    // which keeps the totals as short as they can be, and a total too long
    // to be read ends the attempt.
    pub(super) fn folded(&mut self, id: &str, terms: &[String]) -> Option<String> {
        if !self.fold {
            return None;
        }
        let mut values = vec![];
        for t in terms {
            self.charge(t.len()).ok()?;
            let text = self.mapped(format!("Evaluate {t}"));
            let found = goal::discover(&text, self.folding.min(goal::DEFAULT_BUDGET));
            self.folding = self.folding.checked_sub(found.work)?;
            match found.certificate?.answer {
                goal::Answer::Value { value } => values.push(value.parse::<Q>().ok()?),
                _ => return None,
            }
        }
        while values.len() > 1 {
            let mut next = Vec::with_capacity(values.len().div_ceil(2));
            for pair in values.chunks(2) {
                let total = match pair {
                    [a, b] if id == "sum" => a + b,
                    [a, b] => a * b,
                    [a] => a.clone(),
                    _ => return None,
                };
                if total.numer().bits() + total.denom().bits() > TOTAL_BITS {
                    return None;
                }
                self.charge(1).ok()?;
                next.push(total);
            }
            values = next;
        }
        let empty = if id == "sum" { Q::zero() } else { Q::one() };
        Some(format!("({})", values.pop().unwrap_or(empty)))
    }

    pub(super) fn functional(&mut self, id: &str, args: &[&str], depth: usize) -> Result<String> {
        let bound = |s: &str| {
            let value = self.numbers.get(s.trim()).map_or(s.trim(), String::as_str);
            if value.len() > 48 {
                return Err(LIMIT.to_string());
            }
            value
                .parse::<Q>()
                .map_err(|_| "expected rational endpoint".into())
        };
        let (body, var, op) = match (id, args) {
            ("coefficient", [s, v, k]) => (
                *s,
                v.trim(),
                Observation::Coefficient(self.integer(k, 0)?.try_into().map_err(|_| INDEX)?),
            ),
            ("integral", [s, v, a, b]) => {
                (*s, v.trim(), Observation::Integral(bound(a)?, bound(b)?))
            }
            _ => return Err("invalid polynomial observation".into()),
        };
        self.bind(var)?;
        if var.len() != 1 || self.numbers.contains_key(var) {
            return Err("expected a fresh single-letter polynomial variable".into());
        }
        self.numbers.insert(var.into(), var.into());
        let expanded = self.expr(body, depth);
        self.numbers.shift_remove(var);
        let expanded = expanded?;
        let mut names = IndexSet::from([var.to_string()]);
        for s in expanded.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
            if s.starts_with(|c: char| c.is_ascii_alphabetic()) {
                names.insert(s.into());
            }
        }
        let names = names.into_iter().collect::<Vec<_>>();
        // A quantified coefficient comparison reads its polynomial once.
        // Include the binder because it determines the first coordinate.
        let key = format!("{var}:{expanded}");
        if !self.expansions.contains_key(&key) {
            let terms = goal::polynomial_terms(&expanded, &names)?;
            self.charge(terms.0.len() * (names.len() + 1))?;
            self.expansions.insert(key.clone(), terms);
        }
        let (terms, den) = &self.expansions[&key];
        let mut result = BTreeMap::new();
        let mut weights = BTreeMap::new();
        for (m, c) in terms {
            let k = m[0];
            let w = match weights.entry(k) {
                std::collections::btree_map::Entry::Vacant(e) => e.insert(op.weight(k)?),
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
            };
            if !w.is_zero() {
                *result.entry(&m[1..]).or_insert_with(Q::zero) +=
                    Q::new(c.clone(), den.clone()) * &*w;
            }
        }
        let mut sum = vec![];
        for (m, c) in result.into_iter().rev() {
            if c.is_zero() {
                continue;
            }
            let mut product = vec![];
            if !c.is_one() {
                product.push(format!("({c})"));
            }
            for (name, &k) in names.iter().skip(1).zip(m) {
                match k {
                    0 => {}
                    1 => product.push(name.clone()),
                    _ => product.push(format!("{name}^{k}")),
                }
            }
            sum.push(if product.is_empty() {
                "1".into()
            } else {
                product.join("*")
            });
        }
        Ok(if sum.is_empty() {
            "0".into()
        } else {
            format!("({})", sum.join("+"))
        })
    }
}
