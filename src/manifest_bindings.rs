//! Closed, finite binders. An expression names a value, never a new choice.
//! Resolve dependencies before expansion so YAML mapping order is immaterial.
use super::*;

pub(super) fn identifiers(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|x| !x.is_empty())
}

impl Compiler {
    pub(super) fn define(&mut self, definitions: &Names<Definition>) -> Result<()> {
        let mut pending = definitions
            .keys()
            .map(String::as_str)
            .collect::<IndexSet<_>>();
        while !pending.is_empty() {
            let mut next = None;
            for &id in &pending {
                self.charge(definitions[id].value.len())?;
                if !identifiers(&definitions[id].value).any(|s| pending.contains(s)) {
                    next = Some(id);
                    break;
                }
            }
            let id = next.ok_or("cyclic definitions")?;
            let def = &definitions[id];
            if def.indices.len() > 8 || def.indices.is_empty() && def.filter.is_some() {
                return Err(format!("invalid indices for definitions.{id}"));
            }
            let vars = def
                .indices
                .iter()
                .map(|(x, y)| (x.as_str(), y.as_str()))
                .collect::<Vec<_>>();
            let mut table = BTreeMap::new();
            self.for_indices(&vars, def.filter.as_deref(), &mut |c| {
                if table.len() >= AXES {
                    return Err(LIMIT.into());
                }
                let mut key = vec![];
                for &(x, _) in &vars {
                    if let Some(i) = c.indices.get(x) {
                        key.push(*i)
                    } else {
                        return Err("definition arguments must be integer indices".into());
                    }
                }
                let value = c.expr(&def.value, 0)?;
                table.insert(key, format!("({value})"));
                Ok(())
            })
            .map_err(|e| format!("definitions.{id}: {e}"))?;
            if table.is_empty() {
                return Err(format!("empty definition {id}"));
            }
            self.expressions.insert(id.to_string(), table);
            pending.shift_remove(id);
        }
        Ok(())
    }

    // A k-subset has a unique, sorted tuple of labels. It does not carry
    // an extra ordering, even when the input list was given in a different order.
    pub(super) fn combinations(&mut self, domain: &str) -> Result<Option<Vec<Vec<i64>>>> {
        let Some(body) = domain
            .trim()
            .strip_prefix("subsets(")
            .and_then(|s| s.strip_suffix(')'))
        else {
            return Ok(None);
        };
        let (source, size) = body.split_once(',').ok_or("expected subsets(domain,k)")?;
        let source = source.trim();
        let mut labels = match self.sets.get(source) {
            Some(xs) => xs.clone(),
            None => self.axis(source)?,
        };
        let k = usize::try_from(self.integer(size, 0)?).map_err(|_| DOMAIN)?;
        if k == 0 || k > 8 || k > labels.len() {
            return Err("expected nonempty subsets of size at most eight".into());
        }
        labels.sort_unstable();
        let mut tuples = vec![];
        subsets(labels.len(), k, |positions| {
            if tuples.len() >= AXES {
                return None;
            }
            tuples.push(positions.iter().map(|&i| labels[i]).collect());
            Some(())
        })
        .ok_or(LIMIT)?;
        self.charge(k * tuples.len())?;
        Ok(Some(tuples))
    }
}
