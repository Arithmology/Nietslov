//! Can the engine settle ordinary questions about one unknown, about whole
//! numbers and about long sums? Every answer is compared with a formula, a
//! list of all candidates or plain addition. No control uses the engine.
//! A second study asks Lean to check every answer that has a Lean source.
use crate::{execute, Int, Rational, Result};
use num_traits::{One, Signed, Zero};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex,
    },
    thread,
    time::Instant,
};

type Q = Rational;

fn ratio(a: i64, b: i64) -> Q {
    Q::new(Int::from(a), Int::from(b))
}

fn read(v: &Value) -> Result<Q> {
    let text = v.as_str().ok_or_else(|| format!("no number in {v}"))?;
    text.parse().map_err(|_| format!("no number in {text}"))
}

fn declaration(unknowns: &[(&str, &str)], constraints: &[String], goal: Value) -> Value {
    let unknowns = unknowns.iter().map(|(x, set)| (x.to_string(), json!(set)));
    json!({"version":1,"unknowns":Value::Object(unknowns.collect()),
        "constraints":constraints,"goal":goal})
}

// Replace the answer by a different one of the same kind.
fn alter(answer: &mut Value) -> Result<()> {
    for path in ["/value/polynomial/0", "/value", "/count", "/values/x"] {
        if let Some(v) = answer.pointer_mut(path) {
            *v = json!((read(v)? + Q::one()).to_string());
            return Ok(());
        }
    }
    *answer = json!({"kind":"witness","values":{"x":"0","y":"0"}});
    Ok(())
}

#[derive(Default)]
struct Study {
    // Questions, answers, work and answers with a Lean source.
    families: BTreeMap<&'static str, [u64; 4]>,
    cases: Vec<Value>,
    // Every certificate and whether it has a Lean source, if Lean is to
    // check them.
    kept: Option<Vec<(&'static str, Value, bool)>>,
}

fn lean_source(certificate: &Value) -> Result<Value> {
    execute(&json!({"operation":"lean_source","certificate":certificate}))
}

impl Study {
    /// The checked answer, or None if the question stays open.
    fn ask(&mut self, family: &'static str, manifest: Value) -> Result<Option<Value>> {
        let mut request = json!({"operation":"manifest","manifest":manifest});
        let found = execute(&request)?;
        let certificate = &found["certificate"];
        let solved = !certificate.is_null();
        let replays = |c: &Value| {
            let answer = execute(&json!({"operation":"verify","certificate":c}));
            answer.is_ok_and(|r| r["valid"] == true)
        };
        if solved {
            if !replays(certificate) {
                return Err(format!("no replay: {manifest}"));
            }
            let mut wrong = certificate.clone();
            alter(&mut wrong["proof"]["answer"])?;
            if replays(&wrong) {
                return Err(format!("an altered answer replays: {wrong}"));
            }
            if lean_source(&wrong).is_ok() {
                return Err(format!("an altered answer has a Lean source: {wrong}"));
            }
            request["budget"] = json!(0);
            if !execute(&request)?["certificate"].is_null() {
                return Err(format!("an answer without any work: {manifest}"));
            }
        }
        // True, or why Lean cannot check the answer.
        let lean = match solved.then(|| lean_source(certificate)) {
            None => Value::Null,
            Some(Ok(_)) => json!(true),
            Some(Err(reason)) => json!(reason),
        };
        if let (Some(kept), true) = (&mut self.kept, solved) {
            kept.push((family, certificate.clone(), lean == true));
        }
        let work = found["work"].as_u64().unwrap_or_default();
        let [asked, answered, total, exported] = self.families.entry(family).or_default();
        *asked += 1;
        *answered += u64::from(solved);
        *total += work;
        *exported += u64::from(lean == true);
        self.cases.push(
            json!({"family":family,"manifest":manifest,"answer":found["answer"],
            "plan":certificate["proof"]["composition"]["plan"],"reason":found["reason"],
            "work":work,"lean":lean}),
        );
        Ok(solved.then_some(found))
    }

    fn expect(&mut self, family: &'static str, manifest: Value, right: Check) -> Result<()> {
        let Some(found) = self.ask(family, manifest)? else {
            return Err(format!("no answer: {}", self.cases.last().unwrap()));
        };
        if right(&found["answer"])? {
            Ok(())
        } else {
            Err(format!("wrong answer: {}", self.cases.last().unwrap()))
        }
    }
}

type Check<'a> = &'a dyn Fn(&Value) -> Result<bool>;

// Whether a value is the positive root of n. An algebraic number is the only
// root of its polynomial between two rational ends.
fn is_root(v: &Value, n: i64) -> Result<bool> {
    let n = ratio(n, 1);
    if v.is_string() {
        let v = read(v)?;
        return Ok(v.is_positive() && &v * &v == n);
    }
    let mut sums = [Q::zero(), Q::zero()];
    let mut power = Q::one();
    let coefficients = v["polynomial"].as_array().ok_or("missing polynomial")?;
    for (k, c) in coefficients.iter().enumerate() {
        sums[k % 2] += read(c)? * &power;
        if k % 2 == 1 {
            power *= &n;
        }
    }
    let (low, high) = (read(&v["lower"])?, read(&v["upper"])?);
    let inside = !low.is_negative() && &low * &low < n && n < &high * &high;
    Ok(inside && sums.iter().all(Zero::is_zero))
}

// Every pair in a box that contains all solutions.
fn listed(side: i64, holds: &dyn Fn(i64, i64) -> bool) -> usize {
    let pairs = (-side..=side).flat_map(|x| (-side..=side).map(move |y| (x, y)));
    pairs.filter(|(x, y)| holds(*x, *y)).count()
}

fn extrema(study: &mut Study) -> Result<()> {
    for a in 1..=9 {
        for b in 1..=9 {
            // Equal terms give the least sum. Its square is 4*a*b.
            study.expect(
                "a*x + b/x",
                declaration(
                    &[("x", "positive")],
                    &[],
                    json!({"minimum":format!("{a}*x+{b}/x")}),
                ),
                &|v| is_root(&v["value"], 4 * a * b),
            )?;
        }
    }
    for n in 1..=40 {
        study.expect(
            "shortest sides of a rectangle",
            declaration(
                &[("x", "positive"), ("y", "positive")],
                &[format!("x*y={n}")],
                json!({"minimum":"x+y"}),
            ),
            &|v| is_root(&v["value"], 4 * n),
        )?;
    }
    for k in 1..=20 {
        // A square base of side 2k and height k need the least material.
        study.expect(
            "open box of a given volume",
            declaration(
                &[("x", "positive"), ("h", "positive")],
                &[format!("x^2*h={}", 4 * k * k * k)],
                json!({"minimum":"x^2+4*x*h"}),
            ),
            &|v| Ok(read(&v["value"])? == ratio(12 * k * k, 1)),
        )?;
        // The cubic falls by 4*k^3 between its turning points at -k and k.
        for (goal, value) in [("minimum", -2 * k * k * k), ("maximum", 18 * k * k * k)] {
            study.expect(
                "cubic on a closed interval",
                declaration(
                    &[("x", "real")],
                    &[format!("x>={}", -2 * k), format!("x<={}", 3 * k)],
                    json!({goal:format!("x^3-{}*x", 3 * k * k)}),
                ),
                &|v| Ok(read(&v["value"])? == ratio(value, 1)),
            )?;
        }
    }
    for a in -4..=4 {
        for b in a..=4 {
            let c = 5 * a - b;
            study.expect(
                "quartic with two zeros",
                declaration(
                    &[("x", "real")],
                    &[],
                    json!({"minimum":format!("(x-({a}))^2*(x-({b}))^2+({c})")}),
                ),
                &|v| Ok(read(&v["value"])? == ratio(c, 1)),
            )?;
        }
    }
    Ok(())
}

fn counts(study: &mut Study) -> Result<()> {
    let integers = [("x", "integer"), ("y", "integer")];
    let count = |expected: usize| {
        move |v: &Value| Ok(v["count"].as_str() == Some(expected.to_string().as_str()))
    };
    for a in 1..=3 {
        for b in -1..=1 {
            for c in 1..=3 {
                for n in (1..=41).step_by(4) {
                    // The form is at least 3/4 of the square of x or of y.
                    let points = listed(8, &|x, y| a * x * x + b * x * y + c * y * y == n);
                    let form = format!("{a}*x^2+({b})*x*y+{c}*y^2={n}");
                    study.expect(
                        "points on an ellipse",
                        declaration(&integers, &[form], json!({"count":"all"})),
                        &count(points),
                    )?;
                }
            }
        }
    }
    for x in 0..=9 {
        for y in (-9i64..=9).step_by(2) {
            let (n, d) = (x * x + y * y, x - y);
            let points = listed(13, &|x, y| x * x + y * y == n && x - y == d);
            study.expect(
                "points on a circle and a line",
                declaration(
                    &integers,
                    &[format!("x^2+y^2={n}"), format!("x-y={d}")],
                    json!({"count":"all"}),
                ),
                &count(points),
            )?;
        }
    }
    for n in 1..=12 {
        let points = listed(4, &|x, y| x * x + y * y <= n && x < y);
        study.expect(
            "points in half a disc",
            declaration(
                &integers,
                &[format!("x^2+y^2<={n}"), "x<y".into()],
                json!({"count":"all"}),
            ),
            &count(points),
        )?;
    }
    for n in 1..=12 {
        // A condition without unknowns holds for all points or for none.
        for (condition, holds) in [("x-x<1", true), ("x-x>1", false)] {
            let points = listed(4, &|x, y| x * x + y * y <= n && holds);
            study.expect(
                "a condition without unknowns",
                declaration(
                    &integers,
                    &[format!("x^2+y^2<={n}"), condition.into()],
                    json!({"count":"all"}),
                ),
                &count(points),
            )?;
        }
    }
    for n in (1..=60i64).filter(|n| *n != 2) {
        // Each divisor of n - 2 = (x - 2)*(y + 1) and its negative.
        let rest = (n - 2).abs();
        let divisors = (1..=rest).filter(|d| rest % d == 0).count();
        study.expect(
            "points on a hyperbola",
            declaration(
                &integers,
                &[format!("x*y+x-2*y={n}")],
                json!({"count":"all"}),
            ),
            &count(2 * divisors),
        )?;
    }
    Ok(())
}

fn decisions(study: &mut Study) -> Result<()> {
    let family = "a*x^2 + b*y^2 = c";
    for a in 1..=3i64 {
        for b in [-7, -5, -3, -2, -1, 2, 3i64] {
            for c in -9..=9i64 {
                let holds = |x: i64, y: i64| a * x * x + b * y * y == c;
                let m = declaration(
                    &[("x", "integer"), ("y", "integer")],
                    &[format!("{a}*x^2+({b})*y^2={c}")],
                    json!({"impossible":true}),
                );
                let Some(found) = study.ask(family, m)? else {
                    // Report an open question, unless a small point settles it.
                    if listed(30, &holds) == 0 {
                        continue;
                    }
                    return Err(format!("no answer: {}", study.cases.last().unwrap()));
                };
                let plan = &found["certificate"]["proof"]["composition"]["plan"];
                let right = if found["impossible"] == false {
                    let values = &found["answer"]["values"];
                    let square = |x: &str| read(&values[x]).map(|v| (v.is_integer(), &v * &v));
                    let ((p, x), (q, y)) = (square("x")?, square("y")?);
                    p && q && x * ratio(a, 1) + y * ratio(b, 1) == ratio(c, 1)
                } else if let Some(m) = plan["residues"]["modulus"].as_i64() {
                    let mut pairs = (0..m).flat_map(|x| (0..m).map(move |y| (x, y)));
                    pairs.all(|(x, y)| (a * x * x + b * y * y - c) % m != 0)
                } else {
                    // A sum of squares bounds x and y. So do two factors,
                    // since |a*x| + |s*y| <= |a*c| if a*b = -s^2.
                    let split = (1..30).any(|s| a * b == -s * s);
                    plan == "integer_range" && (b > 0 || split) && listed(30, &holds) == 0
                };
                if !right {
                    return Err(format!("wrong answer: {}", study.cases.last().unwrap()));
                }
            }
        }
    }
    Ok(())
}

fn sums(study: &mut Study) -> Result<()> {
    let evaluate = |text: String| json!({"version":1,"goal":{"evaluate":text}});
    for n in [100, 300, 1000, 3000] {
        for k in 1..=4u32 {
            let total = (1..=n).map(|i| Int::from(i).pow(k)).sum::<Int>();
            study.expect(
                "sum of powers",
                evaluate(format!("sum(i in 1..{n}: i^{k})")),
                &|v| Ok(read(&v["value"])? == Q::from_integer(total.clone())),
            )?;
        }
    }
    for n in (20..=200).step_by(20) {
        study.expect(
            "sum of fractions",
            evaluate(format!("sum(i in 1..{n}: 1/(i*(i+1)))")),
            &|v| Ok(read(&v["value"])? == ratio(n, n + 1)),
        )?;
        study.expect(
            "sum of sums",
            evaluate(format!("sum(i in 1..{n}: sum(j in 1..i: j))")),
            &|v| Ok(read(&v["value"])? == ratio(n * (n + 1) * (n + 2) / 6, 1)),
        )?;
    }
    Ok(())
}

// An open question must say why. The last five are open although the answer
// is known. The least y in x^2 - 61*y^2 = 1 is 226153980. The curve
// y^2 = x^3 - 5 has no integer point, since no prime 4*k + 3 divides
// y^2 + 4 = x^3 - 1. The tower has three points with numbers of up to 2^21
// digits. The product of the first 30 primes has 2^31 integer factorizations.
// The total of the sum has a denominator of tens of thousands of digits.
fn refusals() -> Result<Vec<Value>> {
    let one = |set: &str, constraints: &[&str], goal: Value| {
        let constraints = constraints.iter().map(|s| s.to_string());
        declaration(&[("x", set)], &constraints.collect::<Vec<_>>(), goal)
    };
    let pair = [("x", "integer"), ("y", "integer")];
    let names = ["a", "b", "c", "d", "e", "f", "g", "h"];
    let mut tower = vec!["a>=0".to_string(), "a<=2".into()];
    tower.extend(names.windows(2).map(|w| format!("{}={}^32", w[1], w[0])));
    let primes = [
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
        97, 101, 103, 107, 109, 113,
    ];
    let product = primes.iter().map(|p| Int::from(*p)).product::<Int>();
    let cases = [
        (
            one("positive", &[], json!({"minimum":"1/x"})),
            "the bound is approached but not attained",
        ),
        (
            one("real", &["x>1"], json!({"minimum":"x^2+x"})),
            "the bound is approached but not attained",
        ),
        (
            one("real", &["x!=0"], json!({"minimum":"x+1/x"})),
            "the objective is unbounded",
        ),
        (
            one("real", &[], json!({"minimum":"1/x"})),
            "a divisor vanishes on the domain",
        ),
        (
            one("real", &["x>2", "x<1"], json!({"minimum":"x+1/x"})),
            "inconsistent conditions",
        ),
        (
            one("real", &["x^2<0"], json!({"minimum":"1/(x-x)"})),
            "inconsistent conditions",
        ),
        (
            one("real", &[], json!({"minimum":"x/(x-x)"})),
            "a divisor vanishes on the domain",
        ),
        (
            declaration(&pair, &["x+y=3".into()], json!({"count":"all"})),
            "no certified finite bound",
        ),
        (
            declaration(
                &pair,
                &["x^2-61*y^2=1".into(), "y>0".into()],
                json!({"impossible":true}),
            ),
            "budget exhausted",
        ),
        (
            declaration(&pair, &["y^2=x^3-5".into()], json!({"impossible":true})),
            "budget exhausted",
        ),
        (
            declaration(
                &names.map(|x| (x, "integer")),
                &tower,
                json!({"count":"all"}),
            ),
            "budget exhausted",
        ),
        (
            declaration(&pair, &[format!("x*y={product}")], json!({"count":"all"})),
            "budget exhausted",
        ),
        (
            json!({"version":1,"goal":{"evaluate":"sum(i in 1..4096: 1/(i^2+1))"}}),
            "expression limit",
        ),
    ];
    let mut rows = vec![];
    for (manifest, reason) in cases {
        let found = execute(&json!({"operation":"manifest","manifest":manifest}))?;
        if found["reason"] != reason || !found["certificate"].is_null() {
            return Err(format!("{manifest} gives {}", found["reason"]));
        }
        rows.push(json!({"manifest":manifest,"reason":reason}));
    }
    Ok(rows)
}

fn questions(keep: bool) -> Result<Study> {
    let mut study = Study {
        kept: keep.then(Vec::new),
        ..Study::default()
    };
    extrema(&mut study)?;
    counts(&mut study)?;
    decisions(&mut study)?;
    sums(&mut study)?;
    Ok(study)
}

pub fn study() -> Result<Value> {
    let study = questions(false)?;
    let mut families = vec![];
    for (family, [questions, answered, work, lean]) in &study.families {
        families.push(json!({"family":family,"questions":questions,
            "answered":answered,"lean":lean,"work":work}));
    }
    // Why the other answers have no Lean source.
    let mut missing = BTreeMap::<&str, u64>::new();
    for case in &study.cases {
        if let Some(reason) = case["lean"].as_str() {
            *missing.entry(reason).or_default() += 1;
        }
    }
    Ok(
        json!({"families":families,"refusals":refusals()?,"no_lean":missing,
        "cases":study.cases}),
    )
}

/// Does Lean accept every answer that has a Lean source? Each check runs
/// `verify` with the Lean verifier, several at a time. The other answers
/// are listed as native only.
pub fn lean_study() -> Result<Value> {
    let kept = questions(true)?.kept.unwrap_or_default();
    let next = AtomicUsize::new(0);
    let checked = Mutex::new(vec![None; kept.len()]);
    let start = Instant::now();
    let threads = thread::available_parallelism().map_or(1, |n| n.get());
    thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                let Some((_, certificate, exported)) = kept.get(i) else {
                    break;
                };
                if !exported {
                    continue;
                }
                let request = json!({"operation":"verify","verifier":"lean",
                    "certificate":certificate});
                let begun = Instant::now();
                let valid = execute(&request).map(|r| r["valid"] == true);
                let seconds = begun.elapsed().as_secs_f64();
                checked.lock().unwrap()[i] = Some((valid, seconds));
            });
        }
    });
    let wall = start.elapsed().as_secs_f64();
    // Answers, sources, accepted sources, total and longest seconds.
    let mut families = BTreeMap::<&str, (u64, u64, u64, f64, f64)>::new();
    let mut cases = vec![];
    let mut rejected = vec![];
    let checked = checked.into_inner().map_err(|e| e.to_string())?;
    for (i, ((family, certificate, exported), done)) in kept.iter().zip(checked).enumerate() {
        let (answers, sources, accepted, total, most) = families.entry(family).or_default();
        *answers += 1;
        if !exported {
            cases.push(json!({"family":family,"certificate":certificate,"native_only":true}));
            continue;
        }
        let (valid, seconds) = done.ok_or("a check did not run")?;
        *sources += 1;
        *total += seconds;
        *most = most.max(seconds);
        match &valid {
            Ok(true) => *accepted += 1,
            Ok(false) => rejected.push(json!({"case":i,"error":null})),
            Err(e) => rejected.push(json!({"case":i,"error":e})),
        }
        let valid = valid.unwrap_or(false);
        cases.push(json!({"family":family,"certificate":certificate,"valid":valid}));
    }
    let rows = families.iter().map(|(family, (answers, sources, accepted, ..))| {
        json!({"family":family,"answers":answers,"sources":sources,"accepted":accepted})
    });
    let timing = families.iter().filter(|(_, row)| row.1 > 0);
    let timing = timing.map(|(family, (_, sources, _, total, most))| {
        json!({"family":family,"mean_seconds":total / *sources as f64,"max_seconds":most})
    });
    Ok(
        json!({"families":rows.collect::<Vec<_>>(),"rejected":rejected,
        "timing":{"threads":threads,"wall_seconds":wall,
            "families":timing.collect::<Vec<_>>()},"cases":cases}),
    )
}
