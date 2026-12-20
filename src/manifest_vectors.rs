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
    fn vector(&mut self, s: &str, depth: usize) -> Result<Vec<String>> {
        if s.trim().starts_with('(') {
            let (body, rest) = call(s.trim())?;
            let terms = goal::parts(body, ',')?;
            if !rest.is_empty() || !(2..=32).contains(&terms.len()) {
                return Err("expected 2 to 32 coordinates".into());
            }
            return terms
                .into_iter()
                .map(|t| {
                    if t.trim().is_empty() {
                        return Err(VECTOR.into());
                    }
                    Ok(format!("({})", self.expr(t, depth)?))
                })
                .collect();
        }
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

    pub(super) fn vector_expression(
        &mut self,
        id: &str,
        args: &[&str],
        depth: usize,
    ) -> Result<Option<String>> {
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
                        self.vector(x, depth)?
                    };
                coordinates
                    .into_iter()
                    .map(|c| format!("{c}^2"))
                    .collect::<Vec<_>>()
                    .join("+")
            }
            ("autocorrelation", [x, k]) => {
                let x = self.vector(x, depth)?;
                let k = usize::try_from(self.integer(k, 0)?)
                    .ok()
                    .filter(|&k| k < x.len())
                    .ok_or("lag outside signal")?;
                dot(&x[..x.len() - k], &x[k..])
            }
            ("orient", [p, q, r]) => {
                let mut planar = |s: &str| -> Result<[String; 2]> {
                    self.vector(s, depth)?
                        .try_into()
                        .map_err(|_| "orientation requires two dimensions".into())
                };
                let [a, b] = planar(p)?;
                let [c, d] = planar(q)?;
                let [e, f] = planar(r)?;
                format!("({c}-{a})*({f}-{b})-({e}-{a})*({d}-{b})")
            }
            ("dot" | "distance2" | "inverse_distance", [x, y]) => {
                let xs = self.vector(x, depth)?;
                let ys = self.vector(y, depth)?;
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
                        let u = self.fresh_name()?;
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
}
