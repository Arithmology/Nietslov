//! Expand finite observations using the declared entries as the index set.
use super::*;

fn list(s: &str) -> Vec<&str> {
    s.split(',')
        .flat_map(|x| x.split(" and "))
        .map(str::trim)
        .collect()
}

pub(super) fn ordinal(p: &str) -> Option<usize> {
    Some(
        [
            "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
            "tenth", "eleventh", "twelfth",
        ]
        .iter()
        .position(|&x| x == p)?
            + 1,
    )
}

pub(super) fn powers(d: &mut Declaration, s: &str) -> Option<()> {
    let (exponents, values) = s
        .strip_prefix("sums of ")?
        .split_once(" powers equal to ")?;
    let powers = list(exponents);
    let values = list(values.strip_suffix(" respectively")?);
    if powers.len() != values.len() || powers.len() > 12 {
        return None;
    }
    for (p, value) in powers.into_iter().zip(values) {
        let n = ordinal(p)?;
        let terms = d
            .unknowns
            .keys()
            .map(|x| format!("{x}^{n}"))
            .collect::<Vec<_>>()
            .join("+");
        d.constraints.push(Constraint::Formula(format!(
            "{terms}={}",
            formula(d, value)?
        )));
    }
    Some(())
}

fn count(s: &str, n: usize) -> bool {
    s.is_empty() || number(s.trim()) == Some(n)
}

pub(super) fn expression(d: &Declaration, s: &str) -> Option<String> {
    let (op, body) = if let Some(body) = s.strip_prefix("sum of ") {
        ("+", body)
    } else {
        ("*", s.strip_prefix("product of ")?)
    };
    let n = d.unknowns.len();
    if n == 0 || n > 16 || !d.unknowns.values().all(|v| matches!(v, Unknown::Scalar(_))) {
        return None;
    }
    if let Some(k) = optional(body, &["the "]).strip_suffix("squared pairwise differences") {
        if n < 2 || !count(k, n * (n - 1) / 2) {
            return None;
        }
        let mut terms = vec![];
        for (i, x) in d.unknowns.keys().enumerate() {
            for y in d.unknowns.keys().take(i) {
                terms.push(format!("({x}-{y})^2"))
            }
        }
        return Some(terms.join(op));
    }
    let (expr, scope) = body.split_once(" over ")?;
    let scope = scope
        .strip_suffix(", counting multiplicity")
        .unwrap_or(scope);
    let (prefix, var) = optional(scope, &["the "]).split_once("entries ")?;
    if !count(prefix, n)
        || var.len() != 1
        || !var.as_bytes()[0].is_ascii_alphabetic()
        || d.unknowns.contains_key(var)
    {
        return None;
    }
    let mut term = d.clone();
    term.unknowns
        .insert(var.into(), Unknown::Scalar(Domain::Named("real".into())));
    let term = formula(&term, expr)?;
    Some(
        d.unknowns
            .keys()
            .map(|x| format!("({})", term.replace(var, x)))
            .collect::<Vec<_>>()
            .join(op),
    )
}

// Ordered unnamed entries are exchangeable under these aggregate constraints.
// Generate fresh names only when the text does not refer to an individual.
pub(super) fn anonymous(n: usize, kind: &str, s: &str) -> Option<Declaration> {
    let ids = (0..n).map(|i| format!("v{i}")).collect::<Vec<_>>();
    let mut d = scalars(
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
        kind,
        false,
    );
    for row in list(s) {
        d.constraints.push(Constraint::Formula(aggregate(&d, row)?))
    }
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ask(s: &str) -> Manifest {
        Manifest::Statement {
            version: 1,
            statement: s.into(),
        }
    }

    #[test]
    fn scope_and_multiplicity_must_match() -> Result<()> {
        for s in [
            "Two real numbers x,y have sums of first and second powers equal to 3 respectively. Find xy.",
            "Two real numbers x,y have sum 3 and product 2. Find the sum of t over the three entries t.",
            "Two real numbers x,y have sum 3 and product 2. Find the sum of x over the two entries x.",
            "Two real numbers x,y have sum 3 and product 2. Find the product of the two squared pairwise differences.",
            "Let (x,y) and (y,z) be orthogonal unit vectors in real two-space. Find xy.",
            "Let (x,y) and (z,w) be orthonormal vectors in real three-space. Find xy.",
            "Find the maximum of z^2 on the real circle x^2+y^2=1.",
            "Find the maximum of x^2 on the real circle x^2+x^2=1.",
            "Find the minimum of x^2+y^2+z^2 over the real plane.",
            "Rational x,y satisfy x+y=4 and xy=4. Find the minimum of xy.",
            "How many ordered triples of positive integers have product 8 and sum 6? Repetitions are forbidden.",
        ]{
            let d=ask(s).discover(goal::DEFAULT_BUDGET)?;
            assert!(d.inferred.is_none() && d.certificate().is_none(),"{s}");
        }
        Ok(())
    }

    #[test]
    fn rational_images_require_attainment_and_exact_binding() -> Result<()> {
        let text="Two rational readings a,b have sum 8 and product 12. Find every possible value of a-b.";
        let m = ask(text);
        let d = m.discover(goal::DEFAULT_BUDGET)?;
        let c = d.certificate().unwrap();
        assert!(c.verify_against(&m, None)?);
        assert!(!c.verify_against(&ask(&text.replace("rational", "real")), None)?);
        assert!(matches!(c.proof.answer,goal::Answer::Image{values,..} if values==["-4","4"]));
        let irrational = ask("Rational x satisfies x^2=2. Find every possible value of x^2.");
        let d = irrational.discover(goal::DEFAULT_BUDGET)?;
        assert!(d.inferred.is_some() && d.certificate().is_none());
        Ok(())
    }
}
