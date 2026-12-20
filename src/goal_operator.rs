//! Route a compiled polynomial identity through the same bounded operator
//! solver and proof checker as the structured construct operation.
use super::{Answer, Certificate, Discovery, Goal, SCHEMA};
use crate::{operator, Result};

const PREFIX: &str = "Polynomial operator ";

pub(crate) fn request(p: &operator::Problem) -> Result<String> {
    Ok(format!(
        "{PREFIX}{}",
        serde_json::to_string(p).map_err(|e| e.to_string())?
    ))
}

fn read(s: &str) -> Result<operator::Problem> {
    let body = s
        .strip_prefix(PREFIX)
        .filter(|s| s.len() <= 16384)
        .ok_or("invalid polynomial operator request")?;
    serde_json::from_str(body).map_err(|e| e.to_string())
}

pub(super) fn discover(text: &str, budget: usize) -> Option<Discovery> {
    if !text.starts_with(PREFIX) {
        return None;
    }
    let mut result = Discovery {
        goal: Some(Goal::Determine),
        ..Discovery::default()
    };
    match read(text).and_then(|p| operator::discover(&p, budget)) {
        Err(e) => result.reason = Some(e),
        Ok(d) => {
            result.reason = d.reason.map(str::to_owned);
            result.work = d.work;
            result.certificate = d.certificate.map(|c| Certificate {
                schema: SCHEMA.into(),
                problem: text.into(),
                depth: 0,
                projection: None,
                composition: None,
                answer: Answer::PolynomialIdentity {
                    value: c.answer.value,
                    coefficients: c.answer.coefficients,
                    order: c.order,
                    weights: c.weights,
                },
            })
        }
    }
    Some(result)
}

impl Certificate {
    pub(super) fn polynomial_identity(&self) -> Result<Option<operator::Certificate>> {
        let Answer::PolynomialIdentity {
            value,
            coefficients,
            order,
            weights,
        } = &self.answer
        else {
            return Ok(None);
        };
        if self.schema != SCHEMA
            || self.depth != 0
            || self.projection.is_some()
            || self.composition.is_some()
        {
            return Err("invalid polynomial identity certificate".into());
        }
        let c = operator::Certificate {
            schema: operator::SCHEMA.into(),
            problem: read(&self.problem)?,
            answer: operator::Answer {
                value: value.clone(),
                coefficients: coefficients.clone(),
            },
            order: *order,
            weights: weights.clone(),
        };
        Ok(Some(c))
    }
}

pub(crate) fn coefficients(x: &str, s: &str) -> Result<Vec<String>> {
    const INVALID: &str = "expected a univariate polynomial in the bound variable";
    if s.len() > 1024
        || !s
            .chars()
            .all(|c| c.is_ascii_digit() || x.starts_with(c) || " ()+-*/^".contains(c))
    {
        return Err(INVALID.into());
    }
    let p = super::input::parse(&format!("Expand {s}"))?;
    if p.rows.len() != 1 || !matches!(p.task, Goal::Value | Goal::Polynomial) {
        return Err(INVALID.into());
    }
    if p.vars.is_empty() {
        if let Answer::Value { value } = p.normalized() {
            return Ok(vec![value]);
        }
    }
    if p.vars != [x] {
        return Err(INVALID.into());
    }
    let a = p.coefficients()?;
    if a.len() > 12 {
        return Err(INVALID.into());
    }
    Ok(a.iter().map(ToString::to_string).collect())
}
