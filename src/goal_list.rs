//! List expressions share the polynomial compiler, including unknown entries.
use super::{binary, Expr, Reader, Q, SYNTAX};
use crate::Result;
use num_traits::Zero;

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
    let (label, data) = s.split_once(" of ")?;
    let (label, data) = match (label, data.strip_prefix("squares of ")) {
        ("sum", Some(xs)) => ("sum of squares", xs),
        _ => (label, data),
    };
    let op = match label {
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
    fn entries(&mut self, close: char) -> Result<Vec<Expr>> {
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
        if !self.eat('(') {
            return Err(SYNTAX.into());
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
        let xs = self.entries(')')?;
        let n = xs.len();
        if self.closed {
            let operation = match name {
                "min" => Some(Order::Min),
                "max" => Some(Order::Max),
                "range" => Some(Order::Range),
                "median" => Some(Order::Median),
                _ => None,
            };
            if let Some(operation) = operation {
                return Ok(Expr::Ordered {
                    operation,
                    values: xs,
                });
            }
        }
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
            _ => Err(SYNTAX.into()),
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
    pub(super) fn evaluate(self, xs: &[Expr]) -> Result<Q> {
        let mut data = Vec::with_capacity(xs.len());
        for x in xs {
            let (terms, den) = x.compile(0)?;
            let q = terms
                .first()
                .map_or_else(Q::zero, |(_, n)| Q::new(n.clone(), den));
            if q.numer().bits() > 1024 || q.denom().bits() > 1024 {
                return Err(super::LIMIT.into());
            }
            data.push(q);
        }
        data.sort_unstable();
        let k = data.len() - 1;
        Ok(match self {
            Self::Min => data[0].clone(),
            Self::Max => data[k].clone(),
            Self::Range => &data[k] - &data[0],
            Self::Median => (&data[k / 2] + &data[data.len() / 2]) / crate::Int::from(2),
        })
    }

    pub(super) fn lean(self, xs: &[Expr]) -> String {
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

// Order is meaningful on rationals. A theorem about all fields of
// characteristic zero would not specify the intended comparison.
pub(in crate::goal) fn ordered_proof(expr: &Expr, value: &str) -> Option<String> {
    fn needs_order(e: &Expr) -> bool {
        match e {
            Expr::Ordered { .. } => true,
            Expr::Apply(_, a, b) => needs_order(a) || needs_order(b),
            Expr::Power(x, _) => needs_order(x),
            Expr::Variance { values, .. } => values.iter().any(needs_order),
            _ => false,
        }
    }
    needs_order(expr).then(|| {
        format!(
            "import Std
set_option maxHeartbeats 4000000
def place (x : Rat) : List Rat → List Rat
| [] => [x]
| y :: ys => if x ≤ y then x :: y :: ys else y :: place x ys
theorem certified : {} = ({value} : Rat) := by decide +kernel
#print axioms certified\n",
            expr.lean_over("Rat")
        )
    })
}
