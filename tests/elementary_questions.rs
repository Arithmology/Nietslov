//! Turning points of one coordinate, integer points of polynomial systems
//! and long sums. Every random question is compared with a listing.
use nietslov::{
    execute,
    goal::{discover, Answer, BoundIdentity, CompositionPlan, Resources, DEFAULT_BUDGET},
    lean, Int, Rational,
};
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
};

type Q = Rational;

fn ask(problem: &str) -> Value {
    execute(&json!({"operation":"construct","problem":problem})).unwrap()
}

fn declared(manifest: &Value) -> Value {
    execute(&json!({"operation":"manifest","manifest":manifest})).unwrap()
}

fn replays(certificate: &Value) -> bool {
    let request = json!({"operation":"verify","certificate":certificate});
    execute(&request).unwrap()["valid"] == true
}

fn number(v: &Value) -> Q {
    v.as_str().unwrap().parse().unwrap()
}

fn ratio(a: i64, b: i64) -> Q {
    Q::new(Int::from(a), Int::from(b))
}

// A fixed linear congruential sequence picks the questions.
struct Picks(u64);

impl Picks {
    fn below(&mut self, n: i64) -> i64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        ((self.0 >> 33) % n as u64) as i64
    }
    fn within(&mut self, a: i64, b: i64) -> i64 {
        a + self.below(b - a + 1)
    }
}

fn polynomial(c: &[i64]) -> String {
    let term = |(k, c): (usize, &i64)| match k {
        0 => format!("({c})"),
        _ => format!("({c})*x^{k}"),
    };
    let terms = c.iter().enumerate().map(term).collect::<Vec<_>>();
    terms.join("+")
}

fn at(c: &[i64], x: &Q) -> Q {
    let zero = ratio(0, 1);
    (c.iter().rev()).fold(zero, |s, c| s * x + ratio(*c, 1))
}

#[test]
fn an_optimum_is_a_rational_or_an_exact_algebraic_number() {
    for (problem, value, x) in [
        ("Model positive x; minimum 4*x+9/x", "12", "3/2"),
        ("Model real x,y; x*y=100; x>0; minimum x+y", "20", "10"),
        (
            "Model real x,y; x^2*y=32; x>0; minimum x^2+4*x*y",
            "48",
            "4",
        ),
        ("Model real x; minimum (x-4)^2*(x+1)^2+7", "7", "-1"),
        ("Model natural x; x>0; minimum x+10/x", "19/3", "3"),
        ("Model real x; maximum (2*x-1)/(x^2+2)", "1/2", "2"),
    ] {
        let found = ask(problem);
        assert_eq!(found["answer"]["value"], value, "{problem}");
        assert_eq!(found["answer"]["example"]["x"], x, "{problem}");
        assert_eq!(found["answer"]["identity"], "critical", "{problem}");
        assert!(replays(&found["certificate"]), "{problem}");
    }
    // The coefficients ascend. Exactly one root lies between the ends.
    for (problem, value, coefficients, x) in [
        (
            "Model positive x; minimum 2*x+3/x",
            Some("2*sqrt(6)"),
            json!(["-24", "0", "1"]),
            Some("sqrt(6)/2"),
        ),
        (
            "Model real x; x^2<=2; maximum x",
            Some("sqrt(2)"),
            json!(["-2", "0", "1"]),
            Some("sqrt(2)"),
        ),
        (
            "Model real x; minimum x^4-3*x+1",
            None,
            json!(["1931", "768", "-768", "256"]),
            None,
        ),
    ] {
        let found = ask(problem);
        let answer = &found["answer"];
        assert_eq!(answer["kind"], "algebraic_extremum", "{problem}");
        assert_eq!(answer["value"]["closed"].as_str(), value, "{problem}");
        assert_eq!(answer["value"]["polynomial"], coefficients, "{problem}");
        let point = &answer["example"]["x"];
        assert_eq!(point["closed"].as_str(), x, "{problem}");
        for number_text in [&answer["value"], point] {
            let end = |key: &str| number(&number_text[key]);
            let texts = number_text["polynomial"].as_array().unwrap();
            let c: Vec<i64> = texts
                .iter()
                .map(|c| number(c).to_integer().try_into().unwrap())
                .collect();
            assert!(end("lower") < end("upper"));
            assert!(at(&c, &end("lower")) * at(&c, &end("upper")) < ratio(0, 1));
        }
        assert!(replays(&found["certificate"]), "{problem}");
    }
}

#[test]
fn a_question_without_an_optimum_says_why() {
    for (problem, reason) in [
        (
            "Model positive x; minimum 1/x",
            "the bound is approached but not attained",
        ),
        (
            "Model real x; x>1; minimum x^2+x",
            "the bound is approached but not attained",
        ),
        (
            "Model real x; x!=0; minimum x+1/x",
            "the objective is unbounded",
        ),
        (
            "Model real x; maximum x^4-3*x",
            "the objective is unbounded",
        ),
        (
            "Model real x; minimum 1/x",
            "a divisor vanishes on the domain",
        ),
        // The factor cancels, but the quotient has no value at one.
        (
            "Model real x; minimum (x^2-1)*(x+3)/(x-1)",
            "a divisor vanishes on the domain",
        ),
        (
            "Model real x; x>2; x<1; minimum x+1/x",
            "inconsistent conditions",
        ),
        (
            "Model rational x; x>0; minimum 2*x+3/x",
            "no rational point attains the bound",
        ),
        (
            "Model rational x; real y; x=2*y+1; y>0; minimum 2*y+3/y",
            "no rational point attains the bound",
        ),
        // No rational point is left. An end that is not attained stays open.
        (
            "Model rational x; x^2=2; minimum x",
            "inconsistent conditions",
        ),
        (
            "Model rational x; x>1; minimum x",
            "the bound is approached but not attained",
        ),
        // A divisor that is zero everywhere has no value, unless no point is left.
        (
            "Model real x; x^2<0; minimum 1/(x-x)",
            "inconsistent conditions",
        ),
        (
            "Model integer x; 1<2*x; 2*x<3; x>1; minimum 1/(x-x)",
            "inconsistent conditions",
        ),
        (
            "Model real x; minimum x/(x-x)",
            "a divisor vanishes on the domain",
        ),
        (
            "Model real x,y; x=0; minimum (y+1)/x",
            "a divisor vanishes on the domain",
        ),
        (
            "Model rational x; real y; x=y^2; y>0; minimum 2*y+3/y",
            "a rational coordinate is a fraction of higher degree in the free one",
        ),
        (
            "Model real x,y; minimum x/y+y/x",
            "a quotient needs a single free coordinate",
        ),
    ] {
        let found = ask(problem);
        assert_eq!(found["reason"], reason, "{problem}");
        assert!(found["certificate"].is_null(), "{problem}");
    }
}

#[test]
fn a_rational_coordinate_skips_irrational_points() {
    // For a real x the least value is 2, at x = -sqrt(2).
    let real = ask("Model real x; (x^2-2)^2*(x-5)>=0; minimum x^2");
    assert_eq!(real["answer"]["kind"], "algebraic_extremum");
    assert_eq!(real["answer"]["value"]["closed"], "2");
    assert!(replays(&real["certificate"]));
    for (problem, value) in [
        ("Model rational x; (x^2-2)^2*(x-5)>=0; minimum x^2", "25"),
        // The divisor vanishes only at irrational points.
        ("Model rational x; minimum (x^2-2)^2/(x^2-2)^2", "1"),
    ] {
        let found = ask(problem);
        assert_eq!(found["answer"]["value"], value, "{problem}");
        assert_eq!(found["answer"]["identity"], "critical", "{problem}");
        assert!(replays(&found["certificate"]), "{problem}");
    }
    assert_eq!(
        ask("Model rational x; (x^2-2)^2*(x-5)>=0; minimum x^2")["answer"]["example"]["x"],
        "5"
    );
    // A fixed rational coordinate leaves the free one real.
    let found = ask("Model rational x; real y; x=1; y>0; minimum 2*y+3/y");
    assert_eq!(found["answer"]["value"]["closed"], "2*sqrt(6)");
    assert!(replays(&found["certificate"]));
}

#[test]
fn earlier_proofs_come_first() {
    for (problem, identity) in [
        ("Model real x; x>=1; minimum x^2", "tangent"),
        (
            "Model real x,y; x^2+y^2=41; x*y=20; x>0; minimum x^3+y^3",
            "constant",
        ),
    ] {
        assert_eq!(ask(problem)["answer"]["identity"], identity, "{problem}");
    }
}

#[test]
fn an_altered_optimum_does_not_replay() {
    let solved = |p: &str| discover(p, DEFAULT_BUDGET).certificate.unwrap();
    let rational = solved("Model real x,y; x*y=100; x>0; minimum x+y");
    assert!(rational.verify());
    for (value, x, y) in [("20", "10", "11"), ("25", "5", "20"), ("-20", "-10", "-10")] {
        let mut c = rational.clone();
        let Answer::Extremum {
            value: v, example, ..
        } = &mut c.answer
        else {
            panic!()
        };
        *v = value.into();
        example.insert("x".into(), x.into());
        example.insert("y".into(), y.into());
        assert!(!c.verify(), "{value} at {x}, {y}");
    }
    let mut c = rational.clone();
    c.problem = c.problem.replace("x>0", "x!=0");
    assert!(!c.verify());
    let algebraic = solved("Model positive x; minimum 2*x+3/x");
    assert!(algebraic.verify());
    for change in 0..4 {
        let mut c = algebraic.clone();
        let Answer::AlgebraicExtremum { value, example } = &mut c.answer else {
            panic!()
        };
        match change {
            0 => value.closed = Some("2*sqrt(7)".into()),
            1 => value.polynomial[0] = "-28".into(),
            2 => value.lower = "0".into(),
            _ => drop(example.remove("x")),
        }
        assert!(!c.verify(), "change {change}");
    }
}

#[test]
fn a_quotient_is_proved_only_by_its_turning_points() {
    use BoundIdentity::*;
    let solved = discover("Model positive x; minimum 4*x+9/x", DEFAULT_BUDGET);
    let certificate = solved.certificate.unwrap();
    let identities = [
        None,
        Some(Hankel),
        Some(RankFit { transpose: false }),
        Some(Linear),
        Some(Contacts),
        Some(Tangent),
        Some(Discriminant),
        Some(SymmetricVertex),
        Some(CubicSupport),
        Some(CenteredTrace),
        Some(SphericalSelection),
        Some(KissingBound { dimension: 1 }),
        Some(SumOfSquares),
        Some(SimplexSquares),
        Some(Separation),
        Some(BalancedProduct),
        Some(FiniteImage),
        Some(Mediants),
        Some(Support {
            fourth_powers: false,
        }),
        Some(Sublevel),
        Some(Determinant),
        Some(OrderedGaps),
        Some(PrincipalMinors),
        Some(Critical),
        Some(Constant),
        Some(Capacity { first: 0 }),
        Some(RatioSum { shapiro: false }),
        Some(Spectral { width: 1 }),
    ];
    // The least value 12 at x = 3/2, and the value 13 at x = 1.
    for (bound, x) in [("12", "3/2"), ("13", "1")] {
        for identity in identities {
            let mut c = certificate.clone();
            let Answer::Extremum {
                value,
                example,
                identity: claimed,
                ..
            } = &mut c.answer
            else {
                panic!()
            };
            *value = bound.into();
            example.insert("x".into(), x.into());
            *claimed = identity;
            let honest = bound == "12" && identity == Some(Critical);
            assert_eq!(c.verify(), honest, "{bound} by {identity:?}");
            // Only the honest certificate has a Lean source.
            let lean = json!({"operation":"lean_source","certificate":c});
            assert_eq!(execute(&lean).is_ok(), honest, "{bound} by {identity:?}");
        }
    }
}

#[test]
fn quotients_agree_with_a_dense_sample() {
    let mut pick = Picks(5);
    let (mut rational, mut algebraic, mut open) = (0, 0, 0);
    for _ in 0..160 {
        let (domain, low) = [("real", -12), ("positive", 0), ("real", -12)][pick.below(3) as usize];
        let mut c = |n: i64, k: i64| (0..=n).map(|_| pick.within(-k, k)).collect::<Vec<_>>();
        let (num, mut den) = (c(3, 5), c(2, 4));
        // Two of three divisors stay positive.
        if pick.below(3) > 0 {
            den[2] = den[2].abs() + 1;
            den[0] = den[1] * den[1] / (4 * den[2]) + 1;
        }
        let (a, b) = (pick.within(-3, 2), pick.within(3, 6));
        let maximum = pick.below(2) == 1;
        let goal = if maximum { "maximum" } else { "minimum" };
        let problem = format!(
            "Model {domain} x; x>={a}; x<={b}; {goal} ({})/({})",
            polynomial(&num),
            polynomial(&den)
        );
        let sample = (12 * low..=12 * 12)
            .map(|k| ratio(k, 12))
            .filter(|x| *x >= ratio(a, 1) && *x <= ratio(b, 1))
            .filter(|x| domain == "real" || *x > ratio(0, 1));
        let value = |x: &Q| at(&num, x) / at(&den, x);
        let found = execute(&json!({"operation":"construct","problem":problem}));
        let Ok(found) = found else {
            // A zero polynomial cannot divide.
            assert!(den.iter().all(|c| *c == 0), "{problem}: {found:?}");
            continue;
        };
        if found["certificate"].is_null() {
            open += 1;
            continue;
        }
        assert!(replays(&found["certificate"]), "{problem}");
        let answer = &found["answer"];
        let (best, x, slack) = if answer["kind"] == "extremum" {
            rational += 1;
            let x = number(&answer["example"]["x"]);
            assert_eq!(value(&x), number(&answer["value"]), "{problem}");
            (number(&answer["value"]), x, ratio(0, 1))
        } else {
            algebraic += 1;
            let middle = |v: &Value| (number(&v["lower"]) + number(&v["upper"])) / ratio(2, 1);
            let (best, x) = (middle(&answer["value"]), middle(&answer["example"]["x"]));
            let gap = value(&x) - &best;
            let near = ratio(1, 1000);
            assert!(gap < near && gap > -near, "{problem}: {answer}");
            (best, x, ratio(1, 100_000))
        };
        assert!(
            x >= ratio(a, 1) - &slack && x <= ratio(b, 1) + &slack,
            "{problem}"
        );
        for x in sample {
            assert!(at(&den, &x) != ratio(0, 1), "{problem}: pole at {x}");
            let gap = value(&x) - &best;
            let gap = if maximum { -gap } else { gap };
            assert!(gap >= -slack.clone(), "{problem}: better at {x}");
        }
    }
    assert!(
        rational > 30 && algebraic > 10 && open > 30,
        "{rational} {algebraic} {open}"
    );
}

// Integer points of the system in a box that is known to hold them all.
fn listed(box_size: i64, holds: &dyn Fn(i64, i64) -> bool) -> Vec<(i64, i64)> {
    let side = -box_size..=box_size;
    let all = side.clone().flat_map(|x| side.clone().map(move |y| (x, y)));
    all.filter(|(x, y)| holds(*x, *y)).collect()
}

#[test]
fn counts_agree_with_a_listing() {
    let mut pick = Picks(9);
    let mut zero = 0;
    for _ in 0..120 {
        // The form is at least r^2/2, so that r stays below 17.
        let [a, c] = [0; 2].map(|_| pick.within(1, 4));
        let b = pick.within(-1, 1);
        let [d, e] = [0; 2].map(|_| pick.within(-3, 3));
        let n = pick.within(0, 60);
        let k = pick.within(-3, 3);
        let (guard, other) =
            [("x<y", 0), ("x!=y", 1), ("x+y>=0", 2), ("y>=-20", 3)][pick.below(4) as usize];
        let points = listed(20, &|x, y| {
            a * x * x + b * x * y + c * y * y + d * x + e * y == n
                && [x < y, x != y, x + y >= 0, true][other]
        });
        let equation = format!("{a}*x^2+({b})*x*y+{c}*y^2+({d})*x+({e})*y={n}");
        let found = declared(
            &json!({"version":1,"unknowns":{"x":"integer","y":"integer"},
            "constraints":[equation,guard],"goal":{"count":"all"}}),
        );
        assert_eq!(
            found["answer"]["count"],
            points.len().to_string(),
            "{equation} {guard}"
        );
        assert!(replays(&found["certificate"]));
        zero += usize::from(points.is_empty());

        // Each divisor of n gives one point of a product.
        let n = pick.within(1, 30) * [1, -1][pick.below(2) as usize];
        let points = listed(40, &|x, y| (x - k) * (y + d) == n && x > k - 20);
        let equation = format!("x*y+({d})*x-({k})*y={}", n + k * d);
        let found = declared(
            &json!({"version":1,"unknowns":{"x":"integer","y":"integer"},
            "constraints":[equation,format!("x>{}", k - 20)],"goal":{"count":"all"}}),
        );
        assert_eq!(
            found["answer"]["count"],
            points.len().to_string(),
            "{equation}"
        );
        assert!(replays(&found["certificate"]));
    }
    assert!(zero > 10, "{zero}");
}

#[test]
fn a_decision_has_a_proof_or_a_checked_point() {
    let mut pick = Picks(4);
    let mut kinds = [0; 4];
    for _ in 0..200 {
        let (a, b) = (pick.within(1, 7), pick.within(-7, 7));
        let (h, c) = (pick.within(-2, 2), pick.within(-20, 20));
        let holds = |x: i64, y: i64| a * x * x + b * y * y + h * x * y == c;
        let equation = format!("{a}*x^2+({b})*y^2+({h})*x*y={c}");
        let m = json!({"version":1,"unknowns":{"x":"integer","y":"integer"},
            "constraints":[equation],"goal":{"impossible":true}});
        let found = declared(&m);
        let point = !listed(30, &holds).is_empty();
        if found["certificate"].is_null() {
            assert_eq!(found["reason"], "budget exhausted", "{equation}");
            kinds[3] += 1;
            continue;
        }
        assert!(replays(&found["certificate"]), "{equation}");
        if found["impossible"] == false {
            let read =
                |key: &str| i64::try_from(number(&found["answer"]["values"][key]).to_integer());
            assert!(holds(read("x").unwrap(), read("y").unwrap()), "{equation}");
            kinds[0] += 1;
        } else {
            assert!(!point, "{equation}");
            let plan = &found["certificate"]["proof"]["composition"]["plan"];
            kinds[if plan == "integer_range" { 1 } else { 2 }] += 1;
        }
    }
    assert!(
        kinds[..3].iter().all(|n| *n > 10) && kinds[3] < 10,
        "{kinds:?}"
    );
}

#[test]
fn a_search_ends_once_no_choice_is_left() {
    // The first equation has no integer point. No bound on z is needed.
    for (problem, answer) in [
        ("Model integer x,y,z; x^2-y^2=2; impossible", "empty"),
        ("Model integer x,y,z; x^2-y^2=2; count", "count"),
        (
            "Model natural z; integer y; y^3=64; y^2<=4; impossible",
            "empty",
        ),
        ("Model integer x,z; x^2=2; count", "count"),
    ] {
        let found = ask(problem);
        assert_eq!(found["answer"]["kind"], answer, "{problem}");
        assert!(found["work"].as_u64().unwrap() < 1000, "{problem}");
        assert!(replays(&found["certificate"]), "{problem}");
    }
    for problem in [
        "Model integer x,y,z; x^2-y^2=3; count",
        "Model integer x,y; x+y=3; count",
        "Model integer x,y; x*y=0; count",
    ] {
        assert_eq!(
            ask(problem)["reason"],
            "no certified finite bound",
            "{problem}"
        );
    }
}

#[test]
fn a_condition_without_coordinates_holds_everywhere_or_nowhere() {
    for (problem, count) in [
        ("Model integer x; 1>0; x^2=4; count", "2"),
        ("Model integer x; x-x+1>0; x^2=4; count", "2"),
        ("Model integer x,y; x^2+y^2<=10; x-x<1; count", "37"),
        ("Model integer x,y; x^2+y^2<=10; x-x>1; count", "0"),
        ("Model integer x; 0>1; x^2=4; count", "0"),
    ] {
        let found = ask(problem);
        assert_eq!(found["answer"]["count"], count, "{problem}");
        assert!(replays(&found["certificate"]), "{problem}");
    }
    let found = ask("Model integer x,y; 1>0; x^2+y^2=3; impossible");
    assert_eq!(found["answer"]["kind"], "empty");
    assert!(replays(&found["certificate"]));
    let m = json!({"version":1,"unknowns":{"x":"integer"},"constraints":["1<2","x^2=4"],
        "goal":{"count":"all"}});
    assert_eq!(declared(&m)["answer"]["count"], "2");
}

fn within(problem: &str, budget: u64) -> Value {
    execute(&json!({"operation":"construct","problem":problem,"budget":budget})).unwrap()
}

#[test]
fn long_numbers_cost_work_before_they_are_formed() {
    // Every step of the tower makes the numbers 32 times longer.
    let tower = |n: usize| {
        let names: Vec<char> = ('a'..='h').take(n).collect();
        let list = names.iter().map(char::to_string).collect::<Vec<_>>();
        let steps = names.windows(2).map(|w| format!("{}={}^32", w[1], w[0]));
        let steps = steps.collect::<Vec<_>>().join("; ");
        format!(
            "Model integer {}; a>=0; a<=2; {steps}; count",
            list.join(",")
        )
    };
    assert_eq!(ask(&tower(4))["answer"]["count"], "3");
    assert_eq!(ask(&tower(8))["reason"], "budget exhausted");
    // The product of the first k primes has 2^k divisors, each with two signs.
    let primes = [
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
        97, 101, 103, 107, 109, 113,
    ];
    let product = |k: usize| primes[..k].iter().map(|p| Int::from(*p)).product::<Int>();
    let divisors = |k: usize| format!("Model integer x,y; x*y={}; count", product(k));
    assert_eq!(ask(&divisors(11))["answer"]["count"], "4096");
    assert_eq!(within(&divisors(22), 100)["reason"], "budget exhausted");
    for k in [22, 30] {
        assert_eq!(ask(&divisors(k))["reason"], "budget exhausted", "{k}");
    }
    let vars = "a,b,c,d,e,f,g,h";
    let powers = |k: u32| {
        let terms = vars.split(',').map(|v| format!("{v}^{k}"));
        terms.collect::<Vec<_>>().join("+")
    };
    let count = |k: u32| {
        format!(
            "Model integer {vars}; a+b+c+d+e+f+g+h=1; {}=3; count",
            powers(k)
        )
    };
    for k in [16, 32] {
        assert_eq!(ask(&count(k))["answer"]["count"], "168", "{k}");
    }
    assert_eq!(within(&count(16), 1000)["reason"], "budget exhausted");
    // The same equation with a longer coefficient.
    let work = |c: &str| {
        let found = ask(&format!("Model integer x; x^32*x^32+{c}*x=1; count"));
        assert_eq!(found["answer"]["count"], "0", "{c}");
        found["work"].as_u64().unwrap()
    };
    assert!(work("9999999999") < work(&"9".repeat(47)));
}

#[test]
fn the_reported_work_repeats_an_answer() {
    for problem in [
        "Model positive x; minimum 4*x+9/x",
        "Model positive x; minimum 2*x+3/x",
        "Model integer x,y; x*y=12; count",
        "Model integer x,y; x^2+3*y^2=28; count",
        "Count x*y=4294967296 over nonnegative integers",
        "Model integer x,y; x*y=200560490130; count",
        "Model integer a,b,c,d; a>=0; a<=2; b=a^32; c=b^32; d=c^32; count",
        // Few points, a modulus, a long factorization and a distant point.
        "Model integer x,y; x^2+y^2=3; impossible",
        "Model integer x,y,z; x^3+y^3+z^3=4; impossible",
        "Model integer x,y; x^2-y^2=10000019; impossible",
        "Model integer x,y; x^2-13*y^2=1; y>0; impossible",
    ] {
        let d = discover(problem, DEFAULT_BUDGET);
        let c = d.certificate.unwrap();
        let again = discover(problem, d.work);
        assert_eq!(json!(again.certificate), json!(c), "{problem}");
        assert_eq!(again.work, d.work, "{problem}");
        assert!(
            discover(problem, d.work - 1).certificate.is_none(),
            "{problem}"
        );
        let limits = Resources::with_work(d.work);
        assert_eq!(c.verify_with_resources(limits), Ok(true), "{problem}");
    }
}

#[test]
fn an_altered_exclusion_does_not_replay() {
    let solved = |p: &str| discover(p, DEFAULT_BUDGET).certificate.unwrap();
    let cubes = solved("Model integer x,y,z; x^3+y^3+z^3=4; impossible");
    assert!(cubes.verify());
    let plan = &cubes.composition.as_ref().unwrap().plan;
    assert_eq!(*plan, CompositionPlan::Residues { modulus: 9 });
    for plan in [
        CompositionPlan::Residues { modulus: 0 },
        CompositionPlan::Residues { modulus: 1 },
        CompositionPlan::Residues { modulus: 7 },
        CompositionPlan::Residues { modulus: u64::MAX },
        CompositionPlan::IntegerRange,
        CompositionPlan::Determined,
    ] {
        let mut c = cubes.clone();
        c.composition.as_mut().unwrap().plan = plan;
        assert!(!c.verify(), "{plan:?}");
    }
    let mut c = cubes.clone();
    c.problem = c.problem.replace("=4", "=3");
    assert!(!c.verify());
    let mut c = solved("Model integer x,y; x^2+y^2=3; impossible");
    assert!(c.verify());
    c.problem = c.problem.replace("=3", "=5");
    assert!(!c.verify());
    c.answer = Answer::Count { count: "0".into() };
    assert!(!c.verify());
}

#[test]
fn long_sums_agree_with_adding_the_terms() {
    let value = |goal: &str| {
        let found = declared(&json!({"version":1,"given":{"n":300},"goal":{"evaluate":goal}}));
        assert_eq!(found["status"], "found", "{goal}: {}", found["reason"]);
        assert!(replays(&found["certificate"]), "{goal}");
        let compiled = found["compiled"].as_str().unwrap().to_owned();
        (number(&found["answer"]["value"]), compiled)
    };
    let sum = |a: i64, b: i64, f: &dyn Fn(i64) -> Q| (a..=b).map(f).sum::<Q>();
    for (goal, expected, compiled) in [
        (
            "sum(i in 1..n: i^4)",
            sum(1, 300, &|i| ratio(i.pow(4), 1)),
            "Sum i^4 for i=1..300",
        ),
        (
            "sum(i in 1..1000000: i)",
            ratio(500_000_500_000, 1),
            "Sum i for i=1..1000000",
        ),
        (
            "sum(term in 5..n: term^2-3*term)",
            sum(5, 300, &|i| ratio(i * i - 3 * i, 1)),
            "Sum i^2-3*i for i=5..300",
        ),
        (
            "sum(i in -100..90: i^3)",
            sum(-100, 90, &|i| ratio(i.pow(3), 1)),
            "Sum (i-100)^3 for i=0..190",
        ),
        // Without a closed formula the terms are added while compiling.
        (
            "sum(i in 1..100: 1/(i*(i+1)))",
            ratio(100, 101),
            "Evaluate (100/101)",
        ),
        (
            "sum(i in 1..n where i%3=1: i)-7",
            sum(0, 99, &|k| ratio(3 * k + 1, 1)) - ratio(7, 1),
            "Evaluate (14950)-7",
        ),
        (
            "sum(i in 1..60: sum(j in 1..i: i*j))",
            sum(1, 60, &|i| ratio(i * i * (i + 1) / 2, 1)),
            "Evaluate (1711355)",
        ),
        (
            "product(i in 1..4096: i/(i+1))",
            ratio(1, 4097),
            "Evaluate (1/4097)",
        ),
        // A short sum keeps the text it always had.
        (
            "sum(i in 1..3: i^2)",
            ratio(14, 1),
            "Evaluate ((1^2)+(2^2)+(3^2))",
        ),
    ] {
        let found = value(goal);
        assert_eq!(found, (expected, compiled.to_owned()), "{goal}");
    }
    for (goal, reason) in [
        ("sum(i in 1..1000000: 1/i)", "manifest expansion limit"),
        ("sum(i in 1..2: sum(i in 1..2: i))", "index would shadow i"),
        ("sum(i in 1..n: i^2/x)", "undeclared coordinate x"),
    ] {
        let m = json!({"operation":"manifest","manifest":{"version":1,"given":{"n":300},
            "goal":{"evaluate":goal}}});
        let error = execute(&m).unwrap_err();
        assert!(error.contains(reason), "{goal}: {error}");
    }
    // The product has 82 digits, more than a literal may have. The other
    // totals have tens of thousands.
    for goal in [
        "product(i in 1..60: i)",
        "sum(i in 1..4096: 1/(i^2+1))",
        "product(i in 1..4096: (i^2+7)/(i+2))",
    ] {
        let found = declared(&json!({"version":1,"goal":{"evaluate":goal}}));
        assert_eq!(found["reason"], "expression limit", "{goal}");
    }
}

// One question for each kind of answer that the general methods find, with
// parts of its Lean source and changes that make the claim false or break
// the proof.
const EXPORTED: [(&str, &[(&str, &str)]); 9] = [
    (
        "Model positive x; minimum 4*x+9/x",
        &[
            // The value at the example, the bound, a condition and the example.
            ("= (12 : Rat))", "= (13 : Rat))"),
            ("- (12 : K))", "- (13 : K))"),
            ("(0 < v0 → (0 : K) = 0", "(0 ≤ v0 → (0 : K) = 0"),
            ("let v0 : Rat := 3/2", "let v0 : Rat := 1"),
        ],
    ),
    (
        "Model positive x; minimum 2*x+3/x",
        &[
            // The polynomial of the value, the end of its interval, a
            // condition and the objective.
            ("(-24 : K)", "(-25 : K)"),
            ("< (82191239/16777216 : K)", "< (41095613/8388608 : K)"),
            ("(∀ v0 : K, 0 < v0 →", "(∀ v0 : K, 0 ≤ v0 →"),
            ("0 ≤ (((2 : K) * v0)", "0 ≤ (((1 : K) * v0)"),
        ],
    ),
    (
        "Model positive x; maximum x/(x^2+3)",
        &[(
            "0 ≤ (t / ((t ^ 2) + (3 : K))) - (v0 / ((v0 ^ 2) + (3 : K)))",
            "0 ≤ (v0 / ((v0 ^ 2) + (3 : K))) - (t / ((t ^ 2) + (3 : K)))",
        )],
    ),
    (
        // The equation left for a has two irrational roots, where a = b.
        "Model real a,b; b=a^2-1; a=b^2-1; a!=b; maximum (a-b)^2",
        &[(
            "0 ≤ (1 : K) - ((v0 - v1) ^ 2)",
            "0 ≤ (0 : K) - ((v0 - v1) ^ 2)",
        )],
    ),
    (
        "Model integer x,y; x^2+3*y^2=28; count",
        &[("s.length = 12", "s.length = 13")],
    ),
    (
        "Count x*y+x^2=9 over nonnegative integers",
        &[("= 0 ∧ 0 ≤ v0 ∧ 0 ≤ v1 :=", "= 0 ∧ 0 ≤ v1 :=")],
    ),
    (
        "Model integer x,y; x^2+y^2=3; impossible",
        &[
            ("- (3 : Int)) = 0 := fun", "- (2 : Int)) = 0 := fun"),
            (
                "theorem box : ∀ v0 ∈ range (-1) (1)",
                "theorem box : ∀ v0 ∈ range (0) (1)",
            ),
        ],
    ),
    (
        "Model integer x,y; x^2-3*y^2=2; impossible",
        &[
            ("- (2 : Int)) = 0 := by", "- (1 : Int)) = 0 := by"),
            ("% 3 = 0", "% 2 = 0"),
        ],
    ),
    (
        "Model integer x,y; x^2+y^2=5; impossible",
        &[("⟨(-2 : Int), (1 : Int)", "⟨(-2 : Int), (2 : Int)")],
    ),
];

fn lean_source(certificate: &Value) -> Result<String, String> {
    let reply = execute(&json!({"operation":"lean_source","certificate":certificate}))?;
    Ok(reply.as_str().unwrap().into())
}

// Another answer of the same kind.
fn altered(certificate: &Value) -> Value {
    let mut c = certificate.clone();
    let answer = &mut c["answer"];
    for path in ["/value/polynomial/0", "/value", "/count", "/values/x"] {
        if let Some(v) = answer.pointer_mut(path) {
            *v = json!((number(v) + ratio(1, 1)).to_string());
            return c;
        }
    }
    *answer = json!({"kind":"witness","values":{"x":"0","y":"0"}});
    c
}

#[test]
fn the_new_answers_have_lean_sources() {
    for (problem, _) in EXPORTED {
        let certificate = ask(problem)["certificate"].clone();
        let source = lean_source(&certificate).unwrap();
        assert!(source.ends_with("#print axioms certified\n"), "{problem}");
        // A false answer is refused before any source is written.
        let wrong = altered(&certificate);
        assert!(!replays(&wrong), "{problem}");
        assert!(lean_source(&wrong).is_err(), "{problem}");
    }
}

#[test]
fn answers_beyond_the_lean_exports_name_what_is_missing() {
    for (problem, reason) in [
        // The difference from the value vanishes to a higher order.
        (
            "Model real x; minimum (x^2-2)^2",
            "turning point has no Lean export",
        ),
        // Only two irrational points meet the conditions.
        (
            "Model real a,b; b=a^2-2; a=b^2-2; a!=b; maximum (a-b)^2",
            "turning point has no Lean export",
        ),
        (
            "Model integer x,y; x^2+y^2=20000; count",
            "Lean table limit",
        ),
        (
            "Model integer x,y; x^2+y^2=20001; impossible",
            "Lean table limit",
        ),
    ] {
        let certificate = ask(problem)["certificate"].clone();
        assert!(replays(&certificate), "{problem}");
        for operation in ["lean_source", "verify"] {
            let mut request = json!({"operation":operation,"certificate":certificate});
            if operation == "verify" {
                request["verifier"] = json!("lean");
            }
            assert_eq!(execute(&request).unwrap_err(), reason, "{problem}");
        }
    }
}

fn accepts(source: &str) -> bool {
    let mut child = Command::new("lean")
        .env("ELAN_TOOLCHAIN", lean::TOOLCHAIN.trim())
        .args(["-DwarningAsError=true", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let sent = child.stdin.take().unwrap().write_all(source.as_bytes());
    let status = child.wait().unwrap();
    sent.is_ok() && status.success()
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_accepts_the_new_answers() {
    for (problem, _) in EXPORTED {
        let certificate = ask(problem)["certificate"].clone();
        let request = json!({"operation":"verify","verifier":"lean","certificate":certificate});
        assert_eq!(execute(&request).unwrap()["valid"], true, "{problem}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rejects_altered_new_answers() {
    for (problem, changes) in EXPORTED {
        let source = lean_source(&ask(problem)["certificate"]).unwrap();
        for (part, change) in changes {
            assert!(source.contains(part), "{part}: {source}");
            assert!(
                !accepts(&source.replace(part, change)),
                "{problem}: {change}"
            );
        }
    }
}

#[test]
fn a_rational_turning_point_keeps_its_identity() {
    let c = discover("Model positive x; minimum 4*x+9/x", DEFAULT_BUDGET).certificate;
    let Answer::Extremum { identity, .. } = c.unwrap().answer else {
        panic!()
    };
    assert_eq!(identity, Some(BoundIdentity::Critical));
}

#[test]
fn the_study_answers_every_question() {
    let report = nietslov::research::run("elementary-questions", None).unwrap();
    let mut asked = 0;
    for family in report["families"].as_array().unwrap() {
        assert_eq!(family["questions"], family["answered"], "{family}");
        assert_eq!(family["answered"], family["lean"], "{family}");
        asked += family["questions"].as_u64().unwrap();
    }
    assert_eq!(asked, 1153);
    assert_eq!(report["no_lean"], json!({}));
    assert_eq!(report["cases"].as_array().unwrap().len(), 1153);
    assert_eq!(report["refusals"].as_array().unwrap().len(), 13);
}
