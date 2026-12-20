//! Totals over binary outcomes, mixtures of rows and absorbing states.
//! Keep all unobserved masses or values in the resulting declaration.
use super::*;

fn game(s: &str) -> Option<Declaration> {
    let s=prefix(s,&["in a zero-sum game the row player maximizes and the column player minimizes. The row payoff matrix is "])?;
    let text = s.strip_suffix(". Both may randomize. Find the value of the game")?;
    let w: Table = serde_json::from_str(text).ok()?;
    let rows = w.len();
    let cols = w.first()?.len();
    if !(1..=32).contains(&rows) || !(1..=32).contains(&cols) || w.iter().any(|r| r.len() != cols) {
        return None;
    }
    // For any row mixture, minimizing over a second simplex amounts
    // to the minimum over its vertices.
    let mut d = scalars(&[], "real", false);
    d.unknowns.insert("p".into(), family(rows, "nonnegative"));
    d.given.insert("w".into(), matrix(w));
    d.constraints
        .push(Constraint::Formula(format!("sum(i in 1..{rows}:p(i))=1")));
    d.goal = Goal::Maximum(format!(
        "min(j in 1..{cols}:sum(i in 1..{rows}:w(i,j)*p(i)))"
    ));
    Some(d)
}
fn fixation(s: &str) -> Option<Declaration> {
    let (n, s) =
        prefix(s, &["in a population of "])?.split_once(", the next generation consists of ")?;
    let (size,s)=s.split_once(" independent uniform choices of parents with replacement. Offspring inherit the parent's type. With ")?;
    let (a, s) = s.split_once(" of type A and ")?;
    let b = s.strip_suffix(
        " of type B initially, what is the expected number of generations to fixation",
    )?;
    let (n, a, b) = (number(n)?, number(a)?, number(b)?);
    if !(2..=15).contains(&n) || number(size)? != n || a.checked_add(b)? != n {
        return None;
    }
    let denom = (n as i64).checked_pow(n as u32)?;
    // Convolve the same one-offspring law n times. A homogeneous
    // generation is absorbing and can be reached from any mixed state.
    let mut w = vec![];
    for i in 0..=n {
        let mut row = vec![0; n + 1];
        row[0] = 1;
        for r in 1..=n {
            for j in (1..=r).rev() {
                row[j] = row[j] * (n - i) as i64 + row[j - 1] * i as i64;
            }
            row[0] *= (n - i) as i64;
        }
        w.push(row);
    }
    let last = n + 1;
    let mut d = model(
        w,
        &[],
        &format!("{denom}*v(i)={denom}+sum(j in nodes:w(i,j)*v(j))"),
        Some(format!("i!=1 & i!={last}")),
    )?;
    for j in [1, last] {
        d.constraints.push(Constraint::Formula(format!("v({j})=0")));
    }
    d.goal = Goal::Find(format!("v({})", a + 1));
    Some(d)
}

fn outcomes(s: &str) -> Option<Declaration> {
    let (vars,s)=prefix(s,&["let "])?.split_once(" be the nonnegative percentages in the eight cells of (treatment, outcome if untreated, outcome if treated), in binary order 000 to 111. Observed (treatment,actual outcome) percentages are ")?;
    let (observed,s)=s.split_once(" in binary order. The percentages with positive potential outcomes under no treatment and treatment are respectively ")?;
    let (a, s) = s.split_once(" and ")?;
    let (b, s) = s.split_once(". Assume ")?;
    let (facts, ask) = s.split_once(". ")?;
    let (goal, expr) = objective(ask)?;
    if expr != "percentage with different potential outcomes" {
        return None;
    }
    let ids = names(vars)?;
    let observed = observed
        .split(',')
        .map(|x| x.trim().parse::<u8>().ok())
        .collect::<Option<Vec<_>>>()?;
    let (a, b) = (a.parse::<u8>().ok()?, b.parse::<u8>().ok()?);
    if ids.len() != 8
        || observed.len() != 4
        || observed.iter().map(|&x| u16::from(x)).sum::<u16>() != 100
        || a > 100
        || b > 100
    {
        return None;
    }
    let mut d = scalars(&ids, "nonnegative", false);
    let sum = |test: &dyn Fn(usize, usize, usize) -> bool| {
        (0..8)
            .filter(|i| test(i >> 2, (i >> 1) & 1, i & 1))
            .map(|i| ids[i])
            .collect::<Vec<_>>()
            .join("+")
    };
    for (j, p) in observed.iter().enumerate() {
        let cell = sum(&|t, u, v| 2 * t + if t == 0 { u } else { v } == j);
        d.constraints
            .push(Constraint::Formula(format!("{cell}={p}")));
    }
    for (y, p) in [(sum(&|_, u, _| u == 1), a), (sum(&|_, _, v| v == 1), b)] {
        d.constraints.push(Constraint::Formula(format!("{y}={p}")));
    }
    conditions(&mut d, facts)?;
    d.goal = goal(sum(&|_, u, v| u != v));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    game(s).or_else(|| fixation(s)).or_else(|| outcomes(s))
}
