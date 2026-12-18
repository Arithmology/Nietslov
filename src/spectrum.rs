//! Recover a common domain from the consequences of unnamed actions.
use super::{blindspots, charge, necessity::products, validate_tables, System};
use crate::{
    questions::{Rule, Table},
    Result,
};
use serde::Serialize;
use std::collections::HashMap;

pub const DEFAULT_BUDGET: usize = 1 << 26;

#[derive(Debug, Serialize)]
pub struct Point {
    /// All effects still reachable after a particular prefix.
    pub context: Vec<usize>,
    /// Two effects distinguished here but on no strict subcontext.
    pub separates: [usize; 2],
    /// For each effect, the first effect acting identically on this context.
    pub values: Vec<usize>,
    /// The sole local value unaffected by all prefixes and suffixes, if any.
    pub absorber: Option<usize>,
    /// Local values whose entire image lies in strict subcontexts.
    /// They all induce the empty partial map on the remaining layer.
    pub vanishing: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct Questions {
    pub profiles: Vec<Vec<bool>>,
    pub rules: Vec<Rule>,
    pub basis: Vec<usize>,
    pub decoders: Vec<Rule>,
}

#[derive(Debug, Serialize)]
pub struct Spectrum {
    /// One shortest word per effect, with identity first.
    pub words: Vec<Vec<usize>>,
    /// Appending an action to an effect.
    pub next: System,
    pub points: Vec<Point>,
    /// Only present when every point has a zero and the domain is nonempty.
    pub questions: Option<Questions>,
}

impl Spectrum {
    /// Complete a batch of partial answers about the original actions.
    pub fn apply(&self, answers: &[Vec<Option<bool>>]) -> Result<Vec<Option<Vec<Option<bool>>>>> {
        let q = self.questions.as_ref().ok_or("no common zero test")?;
        let n = self.next.first().ok_or("missing effect graph")?.len();
        if !(1..=64).contains(&n) || q.profiles.iter().any(|r| r.len() != n) {
            return Err("invalid profile width".into());
        }
        Table::observations(&q.profiles).complete(n, answers)
    }
}

// Rows of product are principal right ideals before removing duplicates.
// In a row C, exactly the elements generating smaller rows belong to
// the union D of the strict subcontexts. Compare restrictions to C and D.
fn point(
    context: Vec<usize>,
    size: &[usize],
    product: &System,
    actions: &[usize],
) -> Option<Point> {
    let n = product.len();
    let mut full = HashMap::new();
    let mut smaller = HashMap::new();
    let mut values = Vec::with_capacity(n);
    let mut separates = None;
    for f in 0..n {
        let here: Vec<_> = context.iter().map(|&x| product[x][f]).collect();
        let value = *full.entry(here).or_insert(f);
        values.push(value);
        if separates.is_none() {
            let below: Vec<_> = context
                .iter()
                .filter(|&&x| size[x] < context.len())
                .map(|&x| product[x][f])
                .collect();
            let first = *smaller.entry(below).or_insert(f);
            if values[first] != value {
                separates = Some([first, f]);
            }
        }
    }
    let separates = separates?;
    // A fixed value for each generator on BOTH sides is fixed under
    // every word. Two such values u,v would both equal the value of uv.
    let absorber = (0..n).find(|&f| {
        values[f] == f
            && actions
                .iter()
                .all(|&a| values[product[a][f]] == f && values[product[f][a]] == f)
    });
    // A word can occur on a return to a generator of C exactly when
    // some x in C still generates C after that word. Otherwise everything
    // it leaves is already visible below. Do not equate loss of this
    // distinction with erasure of the entire future.
    let vanishing = (0..n)
        .filter(|&f| values[f] == f && context.iter().all(|&x| size[product[x][f]] < context.len()))
        .collect();
    Some(Point {
        context,
        separates,
        values,
        absorber,
        vanishing,
    })
}

fn derive(system: &System, budget: &mut usize) -> Option<Spectrum> {
    let next = blindspots::effect_graph(system, budget)?;
    let n = next.len();
    charge(budget, n.checked_mul(n)?.checked_mul(2)?)?;
    let (words, product) = products(&next, budget)?;
    let mut contexts = Vec::new();
    let mut size = Vec::with_capacity(n);
    let mut seen = vec![usize::MAX; n];
    for (i, row) in product.iter().enumerate() {
        let mut c = Vec::new();
        for &x in row {
            if seen[x] != i {
                seen[x] = i;
                c.push(x);
            }
        }
        size.push(c.len());
        // Equal-size nested futures coincide. Keep only the first generator.
        if c.len() > 1 && !c.iter().any(|&x| x < i && size[x] == c.len()) {
            contexts.push(c);
        }
    }
    let mut points = vec![];
    for mut c in contexts {
        charge(budget, n.checked_mul(3 * c.len() + next[0].len())?)?;
        c.sort_unstable();
        if let Some(p) = point(c, &size, &product, &next[0]) {
            points.push(p);
        }
    }
    let questions = if !points.is_empty() && points.iter().all(|p| !p.vanishing.is_empty()) {
        let profiles: Vec<Vec<bool>> = points
            .iter()
            .map(|p| {
                next[0]
                    .iter()
                    .map(|&a| p.vanishing.binary_search(&p.values[a]).is_ok())
                    .collect()
            })
            .collect();
        let (rules, basis, decoders) =
            Table::observations(&profiles).discover(next[0].len(), budget)?;
        Some(Questions {
            profiles,
            rules,
            basis,
            decoders,
        })
    } else {
        None
    };
    Some(Spectrum {
        words,
        next,
        points,
        questions,
    })
}

/// No input values, distinguished states, questions or operation labels.
/// None means the work budget was exhausted. Every retained point is
/// necessary relative to its strict subcontexts. Together they separate
/// all effects, by induction from the smallest contexts to the identity.
pub fn discover(system: &System, mut budget: usize) -> Result<Option<Spectrum>> {
    validate_tables(std::slice::from_ref(system))?;
    if system[0].len() > 64 {
        return Err("expected at most 64 actions".into());
    }
    Ok(derive(system, &mut budget))
}
