//! Linear words and labeled cycles. Each position is an independent bit.
//! The same window supplies the starts for runs and adjacent changes.
use super::{compile, range, read, Constraint, Declaration, Goal, Sample};

struct Word {
    n: usize,
    coins: bool,
    circle: bool,
}

impl Word {
    fn new(n: &str, coins: bool, circle: bool) -> Option<Self> {
        let n = read::number(n)?;
        if !(1..=compile::AXES).contains(&n) || (circle && n < 3) {
            return None;
        }
        Some(Self { n, coins, circle })
    }

    fn starts(&self, width: usize) -> Option<String> {
        if width == 0 || width > self.n {
            return None;
        }
        let end = if self.circle {
            self.n
        } else {
            self.n + 1 - width
        };
        Some(format!("1..{end}"))
    }

    fn cell(&self, offset: &str) -> String {
        if self.circle {
            format!("x((i-1+{offset})%{}+1)", self.n)
        } else {
            format!("x(i+{offset})")
        }
    }

    fn mark(&self, label: &str, x: &str) -> Option<String> {
        match (self.coins, label) {
            (true, "head" | "heads") | (false, "one" | "ones") => Some(x.to_owned()),
            (true, "tail" | "tails") | (false, "zero" | "zeros") => Some(format!("(1-{x})")),
            _ => None,
        }
    }

    fn statistic(&self, label: &str) -> Option<String> {
        if label == "changes between adjacent positions"
            || (!self.coins && label == "edges joining different bits")
        {
            // Squared difference is the indicator of unequal binary labels.
            return Some(format!(
                "sum(i in {}: (x(i)-{})^2)",
                self.starts(2)?,
                self.cell("1")
            ));
        }
        Some(format!(
            "sum(i in 1..{}: {})",
            self.n,
            self.mark(label, "x(i)")?
        ))
    }

    fn comparison(&self, fact: &str) -> Option<String> {
        let (prefix, op) = [("at least ", ">="), ("at most ", "<="), ("exactly ", "=")]
            .into_iter()
            .find(|(p, _)| fact.starts_with(p))?;
        let (k, label) = fact[prefix.len()..].split_once(' ')?;
        Some(format!(
            "{}{op}{}",
            self.statistic(label)?,
            read::number(k)?
        ))
    }

    fn restriction(&self, fact: &str) -> Option<Constraint> {
        let Some(run) = fact.strip_prefix("no ") else {
            return Some(Constraint::Formula(self.comparison(fact)?));
        };
        let run = if self.circle {
            run.strip_suffix(", including across the join")
                .unwrap_or(run)
        } else {
            run
        };
        let (len, label) = if let Some(label) = run.strip_prefix("consecutive ") {
            (2, label)
        } else {
            let (len, label) = run.split_once(" consecutive ")?;
            (read::number(len)?, label)
        };
        // Any run of at least len contains an all-marked window of size len.
        let starts = self.starts(len)?;
        let mark = self.mark(label, &self.cell("j"))?;
        Some(Constraint::Each {
            forall: [("i".into(), starts)].into(),
            filter: None,
            require: format!("sum(j in 0..{}: {mark})<{len}", len - 1),
        })
    }

    fn declare(&self, facts: Option<&str>, goal: Goal) -> Option<Declaration> {
        let constraints = facts
            .into_iter()
            .flat_map(|s| s.split(" and "))
            .map(|s| self.restriction(s))
            .collect::<Option<_>>()?;
        Some(
            Sample {
                count: self.n,
                domain: range((0, 1)),
                sampling: None,
            }
            .declaration(constraints, goal),
        )
    }
}

pub(super) fn count(count: &str) -> Option<Declaration> {
    let (shape, rest) = count.split_once("binary strings of length ")?;
    let circle = match shape {
        "" => false,
        "labeled circular " => true,
        _ => return None,
    };
    let (n, facts) = rest.split_once(" have ")?;
    Word::new(n, false, circle)?.declare(Some(facts), Goal::Count("x".into()))
}

pub(super) fn infer(setup: &str, rest: &str) -> Option<Declaration> {
    let (head, observed) = match setup.split_once(" have ") {
        Some((head, facts)) => (head, Some(facts)),
        None => (setup, None),
    };
    let (draw, circle) = if let Some(placed) = head.strip_prefix("place ") {
        (
            placed.strip_suffix(" at labeled positions around a circle")?,
            true,
        )
    } else {
        (head, false)
    };
    let (n, kind) = draw.split_once(" independent fair ")?;
    let coins = match kind {
        "coin flips" => true,
        "bits" => false,
        _ => return None,
    };
    let word = Word::new(n, coins, circle)?;
    let (facts, ask) = if observed.is_some() {
        (observed, rest.strip_prefix("conditional on these facts, ")?)
    } else if let Some(given) = rest.strip_prefix("condition on ") {
        let (facts, ask) = given.split_once(". ")?;
        (Some(facts), ask)
    } else {
        (None, rest)
    };
    let ask = read::prefix(ask, &["what is the ", "find the "])?;
    let goal = if let Some(fact) = ask.strip_prefix("probability of ") {
        Goal::Probability(word.comparison(fact)?)
    } else {
        Goal::Expectation(word.statistic(ask.strip_prefix("expected number of ")?)?)
    };
    word.declare(facts, goal)
}
