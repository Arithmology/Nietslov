//! Make hidden quantities explicit before the polynomial search. A relation
//! can bind an observed value directly or introduce a shared unknown. Neither
//! direction queries the solver to choose a reading.
use super::{article, letter, numeral, Scope, Words};

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Operation {
    Polynomial(&'static str),
    Geometric,
    Harmonic,
    RootMeanSquare,
    Deviation(&'static str),
    Gap,
}

impl Operation {
    fn split<'a>(s: Words<'a>) -> Option<(Self, Words<'a>)> {
        let i = s.iter().position(|x| *x == "of")?;
        Some((Self::read(&s[..i])?, &s[i + 1..]))
    }

    pub(super) fn named<'a>(s: Words<'a>) -> Option<(Self, Words<'a>)> {
        let s = s.strip_prefix(&["the"]).unwrap_or(s);
        if let ["their", op @ ..] = s {
            Some((Self::read(op)?, &s[..1]))
        } else {
            Self::split(s)
        }
    }

    fn read(s: Words<'_>) -> Option<Self> {
        use Operation::*;
        Some(match s {
            ["sum"] => Polynomial("sum"),
            ["product"] => Polynomial("product"),
            ["mean" | "average"] | ["arithmetic", "mean"] => Polynomial("mean"),
            ["population", "variance"] => Polynomial("pvar"),
            ["sample", "variance"] => Polynomial("svar"),
            ["geometric", "mean"] => Geometric,
            ["harmonic", "mean"] => Harmonic,
            ["root", "mean", "square"] => RootMeanSquare,
            ["population", "standard", "deviation"] => Deviation("pvar"),
            ["sample", "standard", "deviation"] => Deviation("svar"),
            ["absolute", "difference"] | ["range"] => Gap,
            _ => return None,
        })
    }
}

// Principal roots and quotients need a defining equation and a domain.
// Only use division where every admissible assignment has a nonzero divisor.
#[derive(Clone, PartialEq)]
pub(super) enum Definition {
    Root(String, usize),
    Quotient(String, String),
}

impl Definition {
    // Factor a reduction before introducing any names. For a reciprocal
    // sum combine two subtrees as (a/b + c/d) = (ad + bc)/(bd).
    // A balanced tree keeps the expression shallow. No member of the
    // original group needs to have a uniquely determined value.
    fn inverse_sum(xs: &[String]) -> (String, String) {
        if let [x] = xs {
            return ("1".into(), x.clone());
        }
        let (left, right) = xs.split_at(xs.len() / 2);
        let (a, b) = Self::inverse_sum(left);
        let (c, d) = Self::inverse_sum(right);
        let mul = |x: String, y: &str| {
            if x == "1" {
                y.to_string()
            } else {
                format!("{x}*{y}")
            }
        };
        (
            format!("({}+{})", mul(a, &d), mul(c, &b)),
            format!("{b}*{d}"),
        )
    }

    fn bind(&self, out: &str, rows: &mut Vec<String>) {
        match self {
            Self::Root(radicand, degree) => {
                rows.push(format!("({out})>=0"));
                rows.push(format!("({out})^{degree}={radicand}"));
            }
            Self::Quotient(top, bottom) => rows.push(format!("({out})*({bottom})={top}")),
        }
    }
}

impl Scope {
    // Infer slots only inside an explicit list. Never introduce a second
    // binding for an already declared group or a missing polynomial argument.
    fn list_entry(&mut self, s: Words<'_>, infer: bool) -> Option<String> {
        if infer {
            match s {
                ["a" | "one", "number"] | ["a", "missing", "number"] if self.group.is_empty() => {
                    self.group.push("u0".into());
                    self.rows.push("inferred real u0".into());
                    return Some("u0".into());
                }
                [x] if letter(x) && !self.group.iter().any(|name| name == x) => {
                    if self.group.iter().any(|name| name == "u0") {
                        return None;
                    }
                    self.group.push(x.to_string());
                    self.rows.push(format!("inferred real {x}"));
                }
                _ => (),
            }
        }
        self.math(s)
    }

    fn represent(&mut self, def: Definition, bound: Option<&str>) -> Option<String> {
        // The inverse direction needs no extra dimension. Keep the principal
        // root guard even when the value was supplied by the question.
        if let Some(value) = bound {
            def.bind(value, &mut self.rows);
            return Some(value.to_owned());
        }
        let i = self
            .definitions
            .iter()
            .position(|old| *old == def)
            .unwrap_or(self.definitions.len());
        let name = format!("aux{i}");
        if i == self.definitions.len() {
            if i >= 8 {
                return None;
            }
            self.rows.push(format!("inferred real {name}"));
            def.bind(&name, &mut self.rows);
            self.definitions.push(def);
        }
        Some(name)
    }

    fn operands(&mut self, s: Words<'_>) -> Option<Vec<String>> {
        if self.reference(s) {
            return Some(self.group.clone());
        }
        // A group declaration can occur inside the first observation.
        if self.group.is_empty()
            && s.iter()
                .any(|w| matches!(*w, "numbers" | "integers" | "reals"))
        {
            self.number_group(s, None)?;
            return Some(self.group.clone());
        }
        let infer = self.group.is_empty() && self.poly.is_empty() && self.points.is_empty();
        let mut xs = vec![];
        let mut rest = s;
        while let Some(i) = rest.iter().position(|&x| matches!(x, "," | "and")) {
            xs.push(self.list_entry(&rest[..i], infer)?);
            rest = if rest[i..].starts_with(&[",", "and"]) {
                &rest[i + 2..]
            } else {
                &rest[i + 1..]
            };
        }
        xs.push(self.list_entry(rest, infer)?);
        if xs.len() < 2 {
            return None;
        }
        // A second list creates a competing plural antecedent.
        self.other_group = true;
        Some(xs)
    }

    fn sign_known(&self, x: &str, strict: bool) -> bool {
        if self.group.iter().any(|name| name == x) {
            return self.positive || (!strict && self.nonnegative);
        }
        numeral(x)
            && x.bytes().all(|c| c.is_ascii_digit() || c == b'.')
            && (!strict || x.bytes().any(|c| matches!(c, b'1'..=b'9')))
    }

    pub(super) fn aggregate(
        &mut self,
        op: Operation,
        items: Words<'_>,
        bound: Option<&str>,
    ) -> Option<String> {
        use Definition::*;
        use Operation::*;
        let (items, transform) = match items {
            ["the", t, "of", s @ ..] | [t, "of", s @ ..] => (s, Some(*t)),
            ["their", t] => (&items[..1], Some(*t)),
            _ => (items, None),
        };
        let xs = self.operands(items)?;
        let n = xs.len();
        if !(2..=32).contains(&n) {
            return None;
        }
        let positive = xs.iter().all(|x| self.sign_known(x, true));
        let nonnegative = positive || xs.iter().all(|x| self.sign_known(x, false));
        let inverses = transform == Some("reciprocals");
        // Move division outside a sum, mean or product when the domain
        // licenses it. Other operations retain individual inverse witnesses.
        let combine =
            positive && inverses && matches!(op, Polynomial("sum" | "mean" | "product") | Harmonic);
        let mut args = Vec::with_capacity(n);
        for x in xs {
            args.push(match transform {
                None => format!("({x})"),
                Some("reciprocals") if combine => format!("({x})"),
                Some("squares") => format!("({x})^2"),
                Some("cubes") => format!("({x})^3"),
                Some("reciprocals") if positive => self.represent(Quotient("1".into(), x), None)?,
                _ => return None,
            })
        }
        let list = args.join(",");
        let definition = match op {
            Polynomial("product") if combine => Quotient("1".into(), format!("product({list})")),
            Polynomial("sum" | "mean") if combine => {
                let (top, den) = Definition::inverse_sum(&args);
                let den = if op == Polynomial("mean") {
                    format!("{n}*{den}")
                } else {
                    den
                };
                Quotient(top, den)
            }
            Polynomial(name) => {
                let value = format!("{name}({list})");
                if let Some(y) = bound {
                    self.rows.push(format!("{value}={y}"))
                }
                return Some(value);
            }
            Geometric if nonnegative || transform == Some("squares") => {
                Root(format!("product({list})"), n)
            }
            Harmonic if combine => Quotient(n.to_string(), format!("sum({list})")),
            Harmonic if positive => {
                let (top, den) = Definition::inverse_sum(&args);
                Quotient(format!("{n}*{den}"), top)
            }
            RootMeanSquare => Root(format!("sumsq({list})/{n}"), 2),
            Deviation(stat) => Root(format!("{stat}({list})"), 2),
            Gap if n == 2 => Root(format!("({}-{})^2", args[0], args[1]), 2),
            _ => return None,
        };
        self.represent(definition, bound)
    }

    pub(super) fn property(&mut self, s: Words<'_>) -> Option<()> {
        let (op, value) = Operation::split(article(s))?;
        let rhs = self.quantity(value)?;
        self.aggregate(op, &["their"], Some(&rhs))?;
        self.have = true;
        Some(())
    }
}
