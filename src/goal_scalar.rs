//! Evaluate closed subexpressions once, before choosing a representation.
//! Keep their definitions as obligations in the final Lean theorem.
use super::{
    list::{self, Order},
    Expr, Problem, Reader, LIMIT, SYNTAX,
};
use crate::{Int, Rational as Q, Result};
use num_integer::{binomial, Integer};
use num_traits::{Signed, ToPrimitive, Zero};

enum Op {
    Evaluate,
    Observation,
    Step(usize, usize),
    Lookup(usize, usize),
    Order(Order),
    Abs,
    Floor,
    Ceil,
    Sqrt,
    Factorial,
    Choose,
    Gcd,
    Lcm,
    Mod,
}

pub(in crate::goal) struct Check {
    op: Op,
    args: Vec<Expr>,
    value: Q,
}

fn bounded(q: Q) -> Result<Q> {
    if q.numer().bits() > 1024 || q.denom().bits() > 1024 {
        return Err(LIMIT.into());
    }
    Ok(q)
}

pub(super) fn closed(e: &Expr) -> Result<Q> {
    // Composed observations already supply exact values for these inputs.
    if let Expr::Number(q) = e {
        return bounded(q.clone());
    }
    let (terms, den) = e.compile(0).map_err(|_| SYNTAX)?;
    bounded(
        terms
            .first()
            .map_or_else(Q::zero, |(_, n)| Q::new(n.clone(), den)),
    )
}

fn natural(q: &Q) -> Result<&Int> {
    if !q.is_integer() || q.is_negative() {
        return Err("expected a natural number".into());
    }
    Ok(q.numer())
}

fn small(q: &Q) -> Result<u32> {
    natural(q)?
        .to_u32()
        .filter(|n| *n <= 128)
        .ok_or(LIMIT.into())
}

impl Reader<'_> {
    pub(super) fn scalar(&mut self, name: &str, args: Vec<Expr>) -> Result<Expr> {
        use super::ReadMode;
        if matches!(
            self.mode,
            ReadMode::Modular | ReadMode::Deferred | ReadMode::Shared | ReadMode::Terms
        ) || (self.mode == ReadMode::RealEquation
            && name == "abs"
            && args.iter().any(Expr::depends_on_variables))
        {
            match (name, args.len()) {
                ("abs" | "sqrt" | "floor" | "ceil" | "factorial", 1)
                | ("choose" | "binom" | "mod" | "gcd" | "lcm", 2)
                | ("min" | "max" | "range" | "median", 1..) => (),
                _ => return Err(SYNTAX.into()),
            }
            return Ok(Expr::Scalar(name.into(), args));
        }
        let (op, value) = reduce(name, &args)?;
        self.checks.push(Check {
            op,
            args,
            value: value.clone(),
        });
        Ok(Expr::Number(value))
    }
}

pub(in crate::goal) fn scalar_value(name: &str, values: Vec<Q>) -> Result<Q> {
    let args = values.into_iter().map(Expr::Number).collect::<Vec<_>>();
    Ok(reduce(name, &args)?.1)
}

fn reduce(name: &str, args: &[Expr]) -> Result<(Op, Q)> {
    use Op::*;
    let (op, value) = match (name, args) {
        ("abs", [x]) => (Abs, closed(x)?.abs()),
        ("floor", [x]) => (Floor, closed(x)?.floor()),
        ("ceil", [x]) => (Ceil, closed(x)?.ceil()),
        ("sqrt", [x]) => {
            let q = closed(x)?;
            if q.is_negative() {
                return Err("negative radicand".into());
            }
            let root = Q::new(q.numer().sqrt(), q.denom().sqrt());
            if &root * &root != q {
                return Err("no rational square root".into());
            }
            (Sqrt, root)
        }
        ("factorial", [x]) => (
            Factorial,
            Q::from_integer((1..=small(&closed(x)?)?).map(Int::from).product()),
        ),
        ("choose" | "binom", [n, k]) => (
            Choose,
            Q::from_integer(binomial(
                Int::from(small(&closed(n)?)?),
                Int::from(small(&closed(k)?)?),
            )),
        ),
        ("gcd" | "lcm" | "mod", [x, y]) => {
            let (x, y) = (closed(x)?, closed(y)?);
            let (a, b) = (natural(&x)?, natural(&y)?);
            match name {
                "gcd" => (Gcd, Q::from_integer(a.gcd(b))),
                "lcm" => (Lcm, Q::from_integer(a.lcm(b))),
                _ if b.is_zero() => return Err("zero modulus".into()),
                _ => (Mod, Q::from_integer(a % b)),
            }
        }
        _ => {
            let order = match name {
                "min" => list::Order::Min,
                "max" => list::Order::Max,
                "range" => list::Order::Range,
                "median" => list::Order::Median,
                _ => return Err(SYNTAX.into()),
            };
            let data = args.iter().map(closed).collect::<Result<_>>()?;
            (Order(order), order.evaluate(data))
        }
    };
    Ok((op, bounded(value)?))
}

impl Check {
    pub(super) fn entry(series: usize, index: usize, arg: Expr, value: Q, step: bool) -> Self {
        Self {
            op: if step {
                Op::Step(series, index)
            } else {
                Op::Lookup(series, index)
            },
            args: vec![arg],
            value,
        }
    }
    pub(super) fn evaluation(expr: Expr, value: Q) -> Self {
        Self {
            op: Op::Evaluate,
            args: vec![expr],
            value,
        }
    }

    // The projected operand is rational even when its witness is not.
    pub(in crate::goal) fn observation(expr: Expr, input: Q, value: Q) -> Self {
        Self {
            op: Op::Observation,
            args: vec![expr, Expr::Number(input)],
            value,
        }
    }

    fn claim(&self) -> String {
        use Op::*;
        let v = format!("({} : Rat)", self.value);
        if let Order(order) = self.op {
            return format!("{} = {v}", order.lean(&self.args));
        }
        if let Observation = self.op {
            let mut facts = vec![];
            crate::goal::composition::scalar_guards(&self.args[0], &mut facts);
            facts.push(format!("{} = {v}", self.args[0].lean_over("Rat")));
            return format!(
                "let v0 : Rat := {}; {}",
                self.args[1].lean_over("Rat"),
                facts.join(" ∧ ")
            );
        }
        let mut bind = format!("let a : Rat := {}; ", self.args[0].lean_over("Rat"));
        if self.args.len() == 2 {
            bind += &format!("let b : Rat := {}; ", self.args[1].lean_over("Rat"));
        }
        let a = "a.den = 1 ∧ 0 ≤ a";
        let both = format!("{a} ∧ b.den = 1 ∧ 0 ≤ b");
        let body = match self.op {
            Step(s, j) => format!("a = entry{s}_{j}"),
            Lookup(s, j) => format!("a = ({j} : Rat) ∧ entry{s}_{j} = {v}"),
            Evaluate => format!("a = {v}"),
            Abs => format!("(if a < 0 then -a else a) = {v}"),
            Floor => format!("(a.floor : Rat) = {v}"),
            Ceil => format!("(a.ceil : Rat) = {v}"),
            Sqrt => format!("0 ≤ {v} ∧ {v} ^ 2 = a"),
            Factorial => format!("{a} ∧ (fac a.num.toNat : Rat) = {v}"),
            Choose => format!("{both} ∧ (choose a.num.toNat b.num.toNat : Rat) = {v}"),
            Gcd => format!("{both} ∧ (Nat.gcd a.num.toNat b.num.toNat : Rat) = {v}"),
            Lcm => format!("{both} ∧ (Nat.lcm a.num.toNat b.num.toNat : Rat) = {v}"),
            Mod => format!("{both} ∧ 0 < b ∧ ((a.num.toNat % b.num.toNat : Nat) : Rat) = {v}"),
            Order(_) | Observation => unreachable!(),
        };
        format!("{bind}{body}")
    }
}

// Keep typeclass synthesis local to small groups of closed facts, even
// for a long sequence. All groups are checked by the kernel.
pub(super) fn conjunction(facts: &[String]) -> (String, String) {
    let mut parts = facts.chunks(8).rev();
    let mut claim = parts.next().unwrap().join(" ∧ ");
    let mut proof = "(by decide +kernel)".to_string();
    for group in parts {
        claim = format!("({}) ∧ ({claim})", group.join(" ∧ "));
        proof = format!("(And.intro (by decide +kernel) {proof})");
    }
    (claim, proof)
}

impl Problem {
    pub(in crate::goal) fn theorem(&self, params: &str, claim: &str, proof: &str) -> String {
        let defs = self.scalar_definitions(false);
        defs + &self.checked_theorem(params, claim, proof)
    }

    pub(in crate::goal) fn scalar_definitions(&self, all: bool) -> String {
        let mut defs = String::new();
        for c in &self.checks {
            if let Op::Step(s, j) = c.op {
                defs += &format!("def entry{s}_{j} : Rat := {}\n", c.value)
            }
        }
        let all = all || self.checks.iter().any(|c| matches!(c.op, Op::Observation));
        if all || self.checks.iter().any(|c| matches!(c.op, Op::Order(_))) {
            defs.push_str(list::SORT);
        }
        if all
            || self
                .checks
                .iter()
                .any(|c| matches!(c.op, Op::Factorial | Op::Choose))
        {
            defs.push_str(crate::goal::composition::NATURAL_DEFS);
        }
        defs
    }

    pub(in crate::goal) fn checked_theorem(
        &self,
        params: &str,
        claim: &str,
        proof: &str,
    ) -> String {
        let head = format!("theorem certified{params} :");
        if self.checks.is_empty() {
            return format!("{head} {claim} := {proof}");
        }
        let checks = self
            .checks
            .iter()
            .map(|c| format!("({})", c.claim()))
            .collect::<Vec<_>>();
        let (checks, exact) = conjunction(&checks);
        format!("{head}\n  ({checks}) ∧ ({claim}) := And.intro {exact} ({proof})")
    }
}
