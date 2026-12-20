//! Euclidean expressions are statements about indexed coordinates. All
//! reductions, including Gram representations, remain in goal discovery.
use super::*;

const VECTOR: &str = "expected a declared vector and index";

fn dot(xs: &[String], ys: &[String]) -> String {
    xs.iter()
        .zip(ys)
        .map(|(x, y)| format!("{x}*{y}"))
        .collect::<Vec<_>>()
        .join("+")
}

impl Compiler {
    fn vector(&mut self, s: &str) -> Result<Vec<String>> {
        let (id, arg) = s.trim().split_once('(').ok_or(VECTOR)?;
        let i = self.integer(arg.strip_suffix(')').ok_or(VECTOR)?, 0)?;
        self.point(id, i)
    }

    fn point(&mut self, id: &str, i: i64) -> Result<Vec<String>> {
        let (_, d) = *self.vectors.get(id).ok_or(VECTOR)?;
        self.charge(16 * d)?;
        (1..=d).map(|j| self.cell(id, &[i, j as i64])).collect()
    }

    fn family(&mut self, id: &str) -> Result<Vec<Vec<String>>> {
        let (n, _) = *self.vectors.get(id).ok_or(VECTOR)?;
        (1..=n).map(|i| self.point(id, i as i64)).collect()
    }

    fn fresh_real(&mut self) -> Result<String> {
        for i in self.names.len()..=AXES * 3 {
            let name = format!("aux{i}");
            if self.names.insert(name.clone()) {
                return Ok(name);
            }
        }
        Err(LIMIT.into())
    }

    pub(super) fn vector_expression(&mut self, id: &str, args: &[&str]) -> Result<Option<String>> {
        let e = match (id, args) {
            ("norm2", [x]) => {
                let x = x.trim();
                let coordinates =
                    if let Some(v) = x.strip_prefix("sum(").and_then(|s| s.strip_suffix(')')) {
                        let rows = self.family(v.trim())?;
                        (0..rows[0].len())
                            .map(|j| {
                                format!(
                                    "({})",
                                    rows.iter()
                                        .map(|r| r[j].as_str())
                                        .collect::<Vec<_>>()
                                        .join("+")
                                )
                            })
                            .collect()
                    } else {
                        self.vector(x)?
                    };
                coordinates
                    .into_iter()
                    .map(|c| format!("{c}^2"))
                    .collect::<Vec<_>>()
                    .join("+")
            }
            ("dot" | "distance2" | "inverse_distance", [x, y]) => {
                let xs = self.vector(x)?;
                let ys = self.vector(y)?;
                if xs.len() != ys.len() {
                    return Err("vector dimension mismatch".into());
                }
                if id == "dot" {
                    dot(&xs, &ys)
                } else {
                    let sum = xs
                        .iter()
                        .zip(&ys)
                        .map(|(x, y)| format!("({x}-{y})^2"))
                        .collect::<Vec<_>>()
                        .join("+");
                    if id == "inverse_distance" {
                        let u = self.fresh_real()?;
                        self.auxiliary.push((u.clone(), format!("({sum})")));
                        return Ok(Some(u));
                    }
                    sum
                }
            }
            ("gram_det" | "simplex_volume2", [v]) => {
                let rows = self.family(v.trim())?;
                let (n, d) = (rows.len(), rows[0].len());
                let gram = id == "gram_det";
                let k = if gram { n } else { d };
                if k > 32 || (!gram && n != d + 1) {
                    return Err(
                        "expected a square Gram or simplex matrix of order at most 32".into(),
                    );
                }
                self.charge(k * k * if gram { d * 16 } else { 16 })?;
                let mut matrix = vec![];
                for row in &rows[..k] {
                    let entries = (0..k)
                        .map(|j| {
                            if gram {
                                dot(row, &rows[j])
                            } else {
                                format!("{}-{}", row[j], rows[k][j])
                            }
                        })
                        .collect::<Vec<_>>();
                    matrix.push(format!("[{}]", entries.join(",")));
                }
                let det = format!("det([{}])", matrix.join(","));
                if gram {
                    det
                } else {
                    let fact = (1..=k as u128).product::<u128>();
                    format!("{det}^2/{}", fact.checked_mul(fact).ok_or(LIMIT)?)
                }
            }
            _ => return Ok(None),
        };
        Ok(Some(format!("({e})")))
    }

    // Only at the outside of a continuous extremum can a bound replace
    // the inner min/max. Keep all restrictions on the original coordinates.
    pub(super) fn target(
        &mut self,
        s: &str,
        rows: &mut Vec<String>,
        facts: &mut Vec<String>,
        maximum: bool,
        finite: bool,
    ) -> Result<String> {
        let name = if maximum { "min" } else { "max" };
        if let Some(tail) = s
            .trim()
            .strip_prefix(name)
            .filter(|s| !finite && s.starts_with('('))
        {
            let (body, rest) = call(tail)?;
            if rest.is_empty() {
                if let Some(terms) = self.aggregate(body, 1)? {
                    let u = self.fresh_real()?;
                    let op = if maximum { "<=" } else { ">=" };
                    // min(f_i) > 0 iff every f_i is positive.
                    let positive: IndexSet<_> = terms.iter().map(|t| format!("{t}>0")).collect();
                    let all = maximum
                        && positive.is_subset(&facts.iter().cloned().collect::<IndexSet<_>>());
                    if all {
                        facts.retain(|f| !positive.contains(f));
                    }
                    if all {
                        facts.push(format!("{u}>0"));
                    }
                    rows.push(format!("real {u}"));
                    facts.extend(terms.iter().map(|t| format!("{u}{op}{t}")));
                    return Ok(u);
                }
            }
        }
        let expression = self.expr(s, 0)?;
        // Leave the outer sum accessible to the streaming model reader.
        if !self.vectors.is_empty()
            && s.trim_start().starts_with("sum(")
            && expression.starts_with('(')
        {
            let (body, rest) = call(&expression)?;
            if rest.is_empty() {
                return Ok(body.to_string());
            }
        }
        Ok(expression)
    }
}
