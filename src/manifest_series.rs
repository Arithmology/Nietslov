//! A recurrence is a definition of successive entries. Its index can
//! refer only to the initialized prefix at each expansion.
use super::*;

impl Compiler {
    pub(super) fn sequence(&mut self, d: &Declaration, id: &str, seq: &Sequence) -> Result<String> {
        let Goal::Find(expr) = &d.goal else {
            return Err("sequence requires a value query".into());
        };
        if d.given.values().any(|g| matches!(g, Given::Matrix { .. }))
            || !d.constraints.is_empty()
            || d.unknowns.len() != 1
            || !self.maps.is_empty()
            || id == "i"
            || seq.initial.is_empty()
            || seq.initial.len() > 64
            || !matches!(
                seq.domain.as_str(),
                "integer" | "real" | "natural" | "positive" | "nonnegative"
            )
        {
            return Err("expected one initialized numeric sequence".into());
        }
        self.bind(&seq.index)?;
        let (lhs, rhs) = seq
            .rule
            .split_once('=')
            .ok_or("expected a recurrence equation")?;
        let lhs = lhs
            .trim()
            .strip_prefix(id)
            .and_then(|s| s.strip_prefix('('))
            .and_then(|s| s.strip_suffix(')'))
            .ok_or(INDEX)?;
        let offset = if lhs == seq.index {
            0
        } else {
            lhs.strip_prefix(&seq.index)
                .and_then(|s| s.strip_prefix('+'))
                .and_then(|s| s.parse::<usize>().ok())
                .filter(|&n| n <= seq.initial.len())
                .ok_or(INDEX)?
        };
        let maximum = seq.through.unwrap_or(64);
        if !(seq.initial.len()..=64).contains(&maximum) {
            return Err("invalid terminal index".into());
        }
        let cells = (1..=maximum)
            .map(|j| (vec![j as i64], format!("{id}({j})")))
            .collect();
        self.cells.insert(id.to_string(), cells);
        self.complete_sequence = seq.through.map(|_| id.into());
        let target = self.expr(expr, 0)?;
        self.complete_sequence = None;
        let mut terms = seq.initial.iter().map(i64::to_string).collect::<Vec<_>>();
        let cells = self.cells.shift_remove(id).unwrap();
        let last = cells
            .iter()
            .rev()
            .find(|(_, entry)| self.used.contains(*entry))
            .ok_or("target does not use sequence")?
            .0[0] as usize;
        let length = seq.through.unwrap_or(last).max(terms.len());
        let cells = self.cells.entry(id.into()).or_default();
        for j in 1..=terms.len() {
            cells.insert(vec![j as i64], format!("{id}({j})"));
        }
        if length == terms.len() {
            return Err("recurrence has no requested steps".into());
        }
        for j in terms.len() + 1..=length {
            self.indices.insert(seq.index.clone(), (j - offset) as i64);
            terms.push(self.expr(rhs, 0)?);
            self.cells[id].insert(vec![j as i64], format!("{id}({j})"));
        }
        // Each access has now been checked at every step. For whole
        // sequence observations keep a single recurrence in the model when possible.
        let mut rule = terms.join(",");
        if self.used.contains(id) && offset == 0 && d.given.is_empty() {
            let mut step = Self::default();
            step.numbers.insert(seq.index.clone(), "i".into());
            step.maps.insert(id.into(), String::new());
            if let Ok(body) = step.expr(rhs, 0) {
                rule = format!("{}|{body}", terms[..seq.initial.len()].join(","));
            }
        }
        let model = format!(
            "Model seq {} {id} {length}={rule}; find {target}",
            seq.domain
        );
        if model.len() > MAX_BYTES {
            return Err(LIMIT.into());
        }
        Ok(model)
    }
}

impl Compiler {
    // When simultaneous equations exceed the ordinary model's eight rows,
    // a fully defined table may still be a sequence. Each right-hand side
    // must read only earlier entries. Every equation is consumed exactly once.
    pub(super) fn ordered(&mut self, d: &Declaration, facts: &[String]) -> Option<String> {
        if !(9..=64).contains(&facts.len()) || d.unknowns.len() != 1 || !self.maps.is_empty() {
            return None;
        }
        let (
            id,
            Unknown::Object(Object::Function {
                to: Domain::Named(domain),
                sampling: None,
                ..
            }),
        ) = d.unknowns.first()?
        else {
            return None;
        };
        if !TYPES.contains(&domain.as_str()) || domain == "positive_integer" {
            return None;
        }
        let Goal::Find(expr) = &d.goal else {
            return None;
        };
        let cells = self.cells.get(id)?;
        if facts.len() != cells.len() {
            return None;
        }
        let equations = facts
            .iter()
            .map(|s| s.split_once('='))
            .collect::<Option<BTreeMap<_, _>>>()?;
        let mut bound = Self::default();
        let mut terms = vec![];
        for (i, key) in cells.values().enumerate() {
            terms.push(bound.expr(equations.get(key.as_str())?, 0).ok()?);
            bound.cells.insert(
                key.clone(),
                BTreeMap::from([(vec![], format!("entry({})", i + 1))]),
            );
        }
        let target = bound.expr(&self.expr(expr, 0).ok()?, 0).ok()?;
        let model = format!(
            "Model seq {domain} entry {}={}; find {target}",
            terms.len(),
            terms.join(",")
        );
        (model.len() <= MAX_BYTES).then_some(model)
    }
}
