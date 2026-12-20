//! Recover the polynomial operands of a finite observation before applying
//! its scalar operations. Assignments giving the same operands need only
//! one evaluation, even when the observation is nonlinear or piecewise.
use super::{
    model, Answer, Expr, Fold, Int, Predicate, Result, Space, Terms, Trial, BAD, LIMIT, Q,
};
use crate::goal::input::{ReadMode, Reader};
use num_traits::Zero;

pub(super) struct Fields {
    pub(super) target: Expr,
    pub(super) tests: Vec<Expr>,
    inputs: Vec<Expr>,
    columns: Vec<(Terms, Int)>,
}

impl Fields {
    // Only prune when every expression is total. A filter must never
    // hide an invalid division, square root or natural-number operation.
    fn filters<'a>(&self, space: &'a Space) -> Vec<Vec<(&'a Predicate, usize)>> {
        fn total(e: &Expr, space: &Space) -> bool {
            match e {
                Expr::Number(_) | Expr::Variable(_) => true,
                Expr::Power(x, _) => total(x, space),
                Expr::Apply('+' | '-' | '*', a, b) => total(a, space) && total(b, space),
                Expr::Scalar(s, _) if s == "mod" => space.natural(e).is_some(),
                Expr::Scalar(s, xs)
                    if matches!(s.as_str(), "abs" | "min" | "max" | "range" | "median") =>
                {
                    xs.iter().all(|e| total(e, space))
                }
                _ => false,
            }
        }
        if space.filters.is_empty()
            || !self
                .tests
                .iter()
                .chain([&self.target])
                .all(|e| total(e, space))
        {
            return vec![];
        }
        let mut out = vec![vec![]; space.axes.len()];
        let mut pending = space.filters.iter().collect::<Vec<_>>();
        while let Some(p) = pending.pop() {
            match p {
                Predicate::All(ps) => pending.extend(ps),
                Predicate::Any(_) => (),
                Predicate::Atom(i, _) => {
                    let e = &self.tests[*i];
                    if let Some(k) = self.inputs.iter().position(|x| x == e) {
                        let mask = e.variables();
                        if let Some(j) = space
                            .axes
                            .iter()
                            .rposition(|a| mask & (1 << a.coordinate) != 0)
                        {
                            out[j].push((p, k))
                        }
                    }
                }
            }
        }
        out
    }

    pub(super) fn prepare(names: &[&str], tests: &[String], query: &str) -> Result<Self> {
        let mut symbols = model::Symbols::new();
        for (i, name) in names.iter().enumerate() {
            let name = model::name(name)?;
            if symbols
                .insert(name.into(), model::Object::Scalar(Expr::Variable(i)))
                .is_some()
            {
                return Err(BAD.into());
            }
        }
        let parse = |text: &str| -> Result<Expr> {
            let mut r = Reader {
                text,
                names: &mut vec![],
                definitions: &[],
                checks: &mut vec![],
                symbols: Some(&symbols),
                mode: ReadMode::Deferred,
                left: 48,
            };
            let e = r.sum()?;
            if r.peek().is_some() || !r.checks.is_empty() || !e.valid_observation() {
                return Err(BAD.into());
            }
            Ok(e)
        };
        let target = parse(query)?;
        let tests = tests
            .iter()
            .map(|s| parse(s.strip_suffix("=0").ok_or(BAD)?))
            .collect::<Result<Vec<_>>>()?;
        let expressions = tests.iter().chain([&target]);
        // Larger conjunctions also need the factored representation.
        // The simultaneous polynomial model has eight equation slots.
        if tests.len() <= 8 && !expressions.clone().any(Expr::symbolic) {
            return Err(BAD.into());
        }
        let mut inputs = vec![];
        for e in expressions {
            e.collect_fields(u16::MAX, &mut inputs);
        }
        let columns = inputs
            .iter()
            .map(|e| e.compile(names.len()))
            .collect::<Result<Vec<_>>>()?;
        if columns.iter().any(|(_, den)| den.bits() > 1024) {
            return Err(LIMIT.into());
        }
        Ok(Self {
            target,
            tests,
            inputs,
            columns,
        })
    }

    pub(super) fn polynomials(&self) -> impl Iterator<Item = &Terms> {
        self.columns.iter().map(|(terms, _)| terms)
    }

    pub(super) fn solve(
        &self,
        space: &Space,
        left: &mut usize,
        trace: &mut Vec<Trial>,
        usage: &mut crate::goal::ResourceUsage,
    ) -> Result<Answer> {
        let polys = self.polynomials().collect::<Vec<_>>();
        let distribution = space.distribution(&polys, left, &self.filters(space), usage)?;
        // Charge the complete set of classes before evaluating any partial
        // operation so the budget never depends on hash iteration order.
        *left = left
            .checked_sub(distribution.0.len())
            .ok_or("budget exhausted")?;
        let mut facts = self
            .inputs
            .iter()
            .cloned()
            .map(|x| (x, Q::zero()))
            .collect::<Vec<_>>();
        let mut values = Vec::with_capacity(self.tests.len());
        space.aggregate(
            distribution,
            self.tests.len(),
            trace,
            |row| {
                for (((_, q), n), (_, den)) in facts.iter_mut().zip(row).zip(&self.columns) {
                    *q = Q::new(n, den.clone());
                }
                // Check even the arms of a disjunction that would short-circuit.
                // A partial expression must be defined throughout the space.
                values.clear();
                for e in &self.tests {
                    values.push(e.evaluate(&facts)?.into_raw().0);
                }
                let v = self.target.evaluate(&facts)?;
                if !space.filters.iter().all(|p| p.holds(&values)) {
                    return Ok(None);
                }
                Ok(Some(if let Fold::Probability(event) = &space.fold {
                    Q::from_integer(Int::from(event.holds(&values)))
                } else {
                    v
                }))
            },
            |v, w| v * Int::from(w),
            |v| v,
        )
    }
}
