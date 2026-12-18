//! List expressions share the polynomial compiler, including unknown entries.
use super::{binary, model::Object, Expr, Reader, Q, SYNTAX};
use crate::Result;

// Preserve commas within a call. The reader checks the actual bracket types.
pub(super) fn fragments(s: &str) -> impl Iterator<Item = &str> {
    let mut depth = 0i32;
    s.split(move |c| match c {
        '(' | '[' | '{' => {
            depth += 1;
            false
        }
        ')' | ']' | '}' => {
            depth -= 1;
            false
        }
        ',' | ';' => depth == 0,
        _ => false,
    })
}

pub(super) fn request(s: &str) -> Option<String> {
    let s = s.strip_prefix("the ").unwrap_or(s);
    if let Some(request) = super::matrix::request(s) {
        return Some(request);
    }
    let (label, data) = s.split_once(" of ")?;
    let (label, data) = match (label, data.strip_prefix("squares of ")) {
        ("sum", Some(xs)) => ("sum of squares", xs),
        _ => (label, data),
    };
    let op = match label {
        "greatest common divisor" => "gcd",
        "least common multiple" => "lcm",
        "square root" => "sqrt",
        "absolute value" => "abs",
        "factorial" => "factorial",
        "sum" => "sum",
        "product" => "product",
        "mean" | "average" | "arithmetic mean" => "mean",
        "population variance" => "pvar",
        "sample variance" => "svar",
        "median" => "median",
        "minimum" => "min",
        "maximum" => "max",
        "range" => "range",
        "sum of squares" => "sumsq",
        _ => return None,
    };
    let data = data.trim();
    let data = data
        .strip_prefix('$')
        .and_then(|s| s.strip_suffix('$'))
        .unwrap_or(data);
    let data = data
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(data);
    let items = data.replace(", and ", ",").replace(" and ", ",");
    Some(format!("{op}({items})"))
}

fn fold(op: char, xs: Vec<Expr>) -> Result<Expr> {
    xs.into_iter()
        .reduce(|a, b| binary(op, a, b))
        .ok_or_else(|| SYNTAX.into())
}

impl Reader<'_> {
    pub(super) fn entries(&mut self, close: char) -> Result<Vec<Expr>> {
        let mut xs = vec![self.sum()?];
        while self.eat(',') {
            xs.push(self.sum()?);
        }
        if !self.eat(close) {
            return Err(SYNTAX.into());
        }
        Ok(xs)
    }

    pub(super) fn reduction(&mut self, name: &str) -> Result<Expr> {
        if self.mode == super::ReadMode::Modular && name != "mod" {
            return Err(SYNTAX.into());
        }
        if matches!(name, "sqrt" | "binom") && self.eat('{') {
            let mut args = vec![self.group('}')?];
            if name == "binom" {
                if !self.eat('{') {
                    return Err(SYNTAX.into());
                }
                args.push(self.group('}')?);
            }
            return self.scalar(name, args);
        }
        if !self.eat('(') {
            return Err(SYNTAX.into());
        }
        if matches!(name, "det" | "trace") {
            return self.matrix_scalar(name);
        }
        if name == "dot" {
            if !self.eat('[') {
                return Err(SYNTAX.into());
            }
            let x = self.entries(']')?;
            if !self.eat(',') || !self.eat('[') {
                return Err(SYNTAX.into());
            }
            let y = self.entries(']')?;
            if !self.eat(')') || x.len() != y.len() {
                return Err("expected two vectors of equal length".into());
            }
            return fold(
                '+',
                x.into_iter()
                    .zip(y)
                    .map(|(a, b)| binary('*', a, b))
                    .collect(),
            );
        }
        // A complete sequence is one list argument. A call such as
        // sum(a(1),a(2)) still follows the ordinary expression path.
        let sequence = self.symbols.and_then(|symbols| {
            let (id, rest) = self.text.split_once(')')?;
            let Object::Sequence(_, len, xs) = symbols.get(id.trim())? else {
                return None;
            };
            Some((rest, *len, xs))
        });
        let (name, xs) = if let Some((rest, len, xs)) = sequence {
            if len != xs.len() {
                return Err("unfinished sequence".into());
            }
            self.text = rest;
            let op = match name {
                "total" => "sum",
                "avg" => "mean",
                "sum" | "mean" | "product" | "sumsq" | "pvar" | "svar" | "min" | "max"
                | "range" | "median" => name,
                _ => return Err(SYNTAX.into()),
            };
            (op, xs.clone())
        } else {
            (name, self.entries(')')?)
        };
        let n = xs.len();
        match name {
            "sum" => fold('+', xs),
            "product" => fold('*', xs),
            "sumsq" => fold(
                '+',
                xs.into_iter()
                    .map(|x| Expr::Power(Box::new(x), 2))
                    .collect(),
            ),
            "mean" => Ok(binary(
                '/',
                fold('+', xs)?,
                Expr::Number(Q::from_integer(n.into())),
            )),
            "svar" if n < 2 => Err("sample variance needs at least two observations".into()),
            "pvar" | "svar" => Ok(Expr::Variance {
                values: xs,
                sample: name == "svar",
            }),
            _ => self.scalar(name, xs),
        }
    }
}

// Use the centered definition in the proof, independently of the moment
// identity used to discover a value.
pub(super) fn lean_variance(values: &[Expr], sample: bool, field: &str) -> String {
    let xs: Vec<_> = values.iter().map(|x| x.lean_over(field)).collect();
    let n = xs.len();
    let denominator = n - usize::from(sample);
    let total = xs.join(" + ");
    let deviations = xs
        .iter()
        .map(|x| format!("({x} - avg)^2"))
        .collect::<Vec<_>>()
        .join(" + ");
    format!("(let avg := ({total}) / ({n} : {field}); ({deviations}) / ({denominator} : {field}))")
}

#[derive(Clone, Copy, Debug)]
pub(in crate::goal) enum Order {
    Min,
    Max,
    Range,
    Median,
}

impl Order {
    pub(super) fn evaluate(self, mut data: Vec<Q>) -> Q {
        data.sort_unstable();
        let k = data.len() - 1;
        match self {
            Self::Min => data[0].clone(),
            Self::Max => data[k].clone(),
            Self::Range => &data[k] - &data[0],
            Self::Median => (&data[k / 2] + &data[data.len() / 2]) / crate::Int::from(2),
        }
    }

    pub(in crate::goal) fn lean(self, xs: &[Expr]) -> String {
        let data = xs
            .iter()
            .map(|x| x.lean_over("Rat"))
            .collect::<Vec<_>>()
            .join(", ");
        let k = xs.len() - 1;
        let select = match self {
            Self::Min => "xs.getD 0 0".into(),
            Self::Max => format!("xs.getD {k} 0"),
            Self::Range => format!("xs.getD {k} 0 - xs.getD 0 0"),
            Self::Median => format!("(xs.getD {} 0 + xs.getD {} 0) / 2", k / 2, xs.len() / 2),
        };
        format!("(let xs := ([{data}] : List Rat).foldr place []; {select})")
    }
}

pub(in crate::goal) const SORT: &str = "def place (x : Rat) : List Rat → List Rat
| [] => [x]
| y :: ys => if x ≤ y then x :: y :: ys else y :: place x ys\n";
