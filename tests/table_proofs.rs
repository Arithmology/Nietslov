//! Lean proofs of counts, sums and optima found by merging partial results.
//! The theorem speaks about a list of all choices in the original question.
use nietslov::{execute, lean};
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn space(problem: &str) -> Value {
    json!({"operation":"construct","problem":problem})
}

fn optimizer(goal: &str, constraints: Value) -> Value {
    json!({"operation":"manifest","manifest":{"version":1,
        "unknowns":{"x":"-2..3","y":"0..5"},"constraints":constraints,
        "goal":{goal:"x^2+y^2"}}})
}

fn solved(request: &Value) -> Value {
    let found = execute(request).unwrap();
    assert_eq!(found["status"], "found", "{request}: {}", found["reason"]);
    found["certificate"].clone()
}

fn source(certificate: &Value) -> Result<String, String> {
    let reply = execute(&json!({"operation":"lean_source","certificate":certificate}))?;
    Ok(reply.as_str().unwrap().into())
}

// The answer sits deeper in the certificate of a manifest.
fn answer(certificate: &mut Value) -> &mut Value {
    match certificate.get("proof").is_some() {
        true => &mut certificate["proof"]["answer"],
        false => &mut certificate["answer"],
    }
}

// Sixteen switches of which one is on. Each choice then counts 16 times and
// the product is too large to be listed in place of a table.
fn switches() -> (String, String) {
    let names: Vec<_> = (0..16).map(|i| format!("s{i}")).collect();
    (names.join(","), names.join("+") + "=1")
}

fn every_kind() -> Vec<(Value, &'static str)> {
    let (names, one) = switches();
    let ask = |goal: &str| {
        solved(&space(&format!(
            "Space a in 0..2; b in [3,-1,3]; {names} in 0..1; where max(a,b)>=a+1 & {one}; {goal}"
        )))
    };
    vec![
        (ask("count"), "output.length = 96"),
        (ask("sum a*b"), "output.sum = 288"),
        (
            ask("expectation a+b"),
            "output ≠ [] ∧ (output.sum : Rat) / output.length = 4",
        ),
        (
            ask("probability a=1"),
            "Given.output ≠ [] ∧ (output.length : Rat) / Given.output.length = 1/3",
        ),
        (
            ask("minimum a*b-b"),
            "(-3) ∈ output ∧ ∀ a ∈ output, a ≥ (-3)",
        ),
        (ask("maximum a*b-b"), "3 ∈ output ∧ ∀ a ∈ output, a ≤ 3"),
        (
            solved(&optimizer("minimizer", json!(["x+y=3"]))),
            "gives 2 1 = [5] ∧ ∀ a ∈ output, a ≥ 5",
        ),
        (
            solved(&optimizer("maximizer", json!(["2*x+2*y=5"]))),
            "output = []",
        ),
    ]
}

#[test]
fn the_proof_states_the_original_question() {
    let c = solved(&space(
        "Space a in 0..2; b in [3,-1,3]; c in 0..1; let t=a-(b-c); \
         where max(a,b)>=c & a*b!=3 & a^2<5; maximum t*t",
    ));
    let source = source(&c).unwrap();
    let question = "\
def d0 : List Int := [0, 1, 2]
def d1 : List Int := [3, -1, 3]
def d2 : List Int := [0, 1]
noncomputable def output : List Int :=
  d0.flatMap fun (v0 : Int) => -- a
  d1.flatMap fun (v1 : Int) => -- b
  d2.flatMap fun (v2 : Int) => -- c
  only (max v0 v1 ≥ v2) <|
  only (v0 * v1 ≠ 3) <|
  only (v0 ^ (2 : Nat) < 5) <|
  [(v0 - (v1 - v2)) * (v0 - (v1 - v2))]
";
    assert!(source.contains(question), "{source}");
}

#[test]
fn every_kind_of_answer_has_its_own_claim() {
    for (mut c, claim) in every_kind() {
        let source_text = source(&c).unwrap();
        assert!(source_text.contains("namespace Nietslov.Table"), "{claim}");
        let theorem = source_text.split("theorem certified : ").nth(1).unwrap();
        assert!(theorem.starts_with(claim), "{claim}: {theorem}");
        // The exporter fills the table itself and rejects any other answer.
        let right = answer(&mut c).clone();
        let wrong = match right["kind"].as_str().unwrap() {
            "count" => vec![json!({"kind":"count","count":"97"})],
            "value" => vec![json!({"kind":"value","value":"2"})],
            "empty" => vec![json!({"kind":"value","value":"0"})],
            "extremum" => [("5", "1", "1"), ("4", "2", "1"), ("9", "0", "3")]
                .map(|(value, x, y)| {
                    json!({"kind":"extremum","value":value,"example":{"x":x,"y":y}})
                })
                .to_vec(),
            kind => panic!("{kind}"),
        };
        for other in wrong {
            *answer(&mut c) = other.clone();
            assert!(source(&c).is_err(), "{claim}: {other}");
        }
        *answer(&mut c) = right;
        assert!(source(&c).is_ok(), "{claim}");
    }
}

#[test]
fn tables_agree_with_a_listing_of_all_choices() {
    // A fixed linear congruential sequence picks the questions.
    let mut state = 20u64;
    let mut pick = |n: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (state >> 33) % n
    };
    let (names, one) = switches();
    let mut kinds = [0; 4];
    for _ in 0..80 {
        let d = [0; 3].map(|_| {
            let low = pick(4) as i64 - 2;
            (0..=pick(4) as i64).map(|i| low + i).collect::<Vec<_>>()
        });
        let k = [0; 6].map(|_| pick(5) as i64 + 1);
        let bound = pick(9) as i64;
        let (test, op) = (pick(3), pick(3) as usize);
        let holds = |x: i64, y: i64, z: i64| {
            let v = k[0] * x - k[1] * y + z.max(x * y);
            let first = [v == bound, v != bound, v <= bound][op];
            first && [x != z, x.max(k[2] * y) != 1, y * y * z <= 4][test as usize]
        };
        let value = |x: i64, y: i64, z: i64| k[3] * x * z + k[4] * y - x.max(z) * k[5];
        let mut found = vec![];
        for &x in &d[0] {
            for &y in &d[1] {
                let all = d[2].iter().filter(|&&z| holds(x, y, z));
                found.extend(all.map(|&z| value(x, y, z)));
            }
        }
        let other = [
            "x!=z".into(),
            format!("max(x,{}*y)!=1", k[2]),
            "y^2*z<=4".into(),
        ];
        let facts = format!(
            "Space x in {:?}; y in {:?}; z in {:?}; {names} in 0..1; where {}*x-{}*y+max(z,x*y){}{bound} & {} & {one}",
            d[0], d[1], d[2], k[0], k[1], ["=", "!=", "<="][op], other[test as usize]
        );
        let target = format!("{}*x*z+{}*y-max(x,z)*{}", k[3], k[4], k[5]);
        let total = found.iter().sum::<i64>();
        for (i, (goal, expected)) in [
            ("count", Some(16 * found.len() as i64)),
            ("sum", Some(16 * total)),
            ("minimum", found.iter().min().copied()),
            ("maximum", found.iter().max().copied()),
        ]
        .into_iter()
        .enumerate()
        {
            let question = match goal {
                "count" => format!("{facts}; count"),
                _ => format!("{facts}; {goal} {target}"),
            };
            let Some(expected) = expected else {
                assert!(execute(&space(&question)).unwrap()["certificate"].is_null());
                continue;
            };
            let mut c = solved(&space(&question));
            let found = answer(&mut c);
            let field = if goal == "count" { "count" } else { "value" };
            assert_eq!(found[field], expected.to_string(), "{question}");
            // The export fails unless its own table gives this answer.
            let source = source(&c).unwrap_or_else(|e| panic!("{question}: {e}"));
            kinds[i] += usize::from(source.contains("namespace Nietslov.Table"));
        }
    }
    assert!(kinds.iter().all(|&n| n > 40), "{kinds:?}");
}

#[test]
fn long_listings_become_tables() {
    let proof = |n: usize| {
        let c = solved(&space(&format!(
            "Space x,y,z in 0..{n}; where mod(x+2*y+z,7)=3 & abs(x-y)>min(y,z); count"
        )));
        source(&c).unwrap()
    };
    let small = proof(9);
    assert!(small.contains(".zipIdx.flatMap") && !small.contains("Nietslov.Table"));
    let large = proof(19);
    assert!(
        large.contains("  only ((v0 + 2 * v1 + v2) % 7 = 3) <|\n"),
        "{large}"
    );
    assert!(
        large.contains("  only (max (v0 - v1) (0 - (v0 - v1)) > min v1 v2) <|\n"),
        "{large}"
    );
}

#[test]
fn a_question_too_large_for_lean_is_refused() {
    let names: Vec<_> = (0..120).map(|i| format!("x{i}")).collect();
    let pairs = |step| {
        let pair = names.iter().zip(names.iter().skip(step));
        pair.map(|(a, b)| format!("{a}+{b}<=1")).collect::<Vec<_>>()
    };
    let wide = format!(
        "Space {} in 0..1; where {} & {} & {}; maximum {}",
        names.join(","),
        pairs(1).join(" & "),
        pairs(2).join(" & "),
        pairs(3).join(" & "),
        names.join("+")
    );
    let deep = "Space a,b,c in 1..96; where a^2+b^2+c^2=3*a*b*c; count";
    for (question, field, expected) in [(wide.as_str(), "value", "30"), (deep, "count", "34")] {
        let mut c = solved(&space(question));
        assert_eq!(answer(&mut c)[field], expected);
        let native = execute(&json!({"operation":"verify","certificate":c}));
        assert_eq!(native.unwrap()["valid"], true);
        assert_eq!(source(&c).unwrap_err(), "Lean table limit");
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
fn lean_accepts_every_kind_of_table() {
    for (c, claim) in every_kind() {
        let request = json!({"operation":"verify","verifier":"lean","certificate":c});
        assert_eq!(execute(&request).unwrap()["valid"], true, "{claim}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rejects_an_altered_table() {
    let c = solved(&optimizer("minimizer", json!(["x+y=3"])));
    let source = source(&c).unwrap();
    assert!(accepts(&source));
    for (part, change) in [
        // The claim, the question as a reader sees it, one step of the
        // table, and the choices the table goes through.
        ("∀ a ∈ output, a ≥ 5", "∀ a ∈ output, a ≥ 6"),
        (
            "=> -- y\n  only (v0 + v1 = 3)",
            "=> -- y\n  only (v0 + v1 = 4)",
        ),
        ("s.over d1 fun v", "s.over d0 fun v"),
        ("def order : Box := [(0, d0)", "def order : Box := [(0, d1)"),
    ] {
        assert!(source.contains(part), "{part}: {source}");
        assert!(!accepts(&source.replace(part, change)), "{change}");
    }
}
