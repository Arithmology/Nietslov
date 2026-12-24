//! Optional external checker. Only exact numbers enter the bundled Lean proof.
use crate::{exclusion::Certificate, Rational, Result};
use std::io::Write;
use std::process::{Command, Output, Stdio};

const CHECKER: &str = include_str!("../lean/Limit.lean");
pub const TOOLCHAIN: &str = include_str!("../lean/lean-toolchain");

fn rationals(xs: &[Rational]) -> String {
    xs.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

fn instance(c: &Certificate) -> String {
    let updates = c
        .updates
        .iter()
        .map(|(a, b)| format!("({a}, {b})"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{CHECKER}\nopen Nietslov\n\
        def problem : Problem := ⟨[{}], [{updates}], {}⟩\n\
        def witness : Witness := ⟨{}, {}, [{}], {:?}, {:?}⟩\n",
        rationals(&c.seeds),
        c.target,
        c.interval[0],
        c.interval[1],
        rationals(&c.points),
        c.cycle,
        c.suffix
    )
}

/// Self-contained Lean file. The theorem concerns the problem, not the checker.
pub fn source(c: &Certificate) -> String {
    instance(c) + "theorem certified : Limit problem := sound problem witness (by decide +kernel)\n#print axioms certified\n"
}

fn lean() -> Command {
    let mut cmd = Command::new("lean");
    cmd.env("ELAN_TOOLCHAIN", TOOLCHAIN.trim());
    cmd
}

fn check(source: &str) -> Result<Output> {
    let mut child = lean()
        .args(["-DwarningAsError=true", "--stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("cannot start Lean ({e})"))?;
    let sent = child.stdin.take().unwrap().write_all(source.as_bytes());
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    sent.map_err(|e| e.to_string())?;
    Ok(output)
}

fn proved(output: &Output, name: &str) -> bool {
    let text = String::from_utf8_lossy(&output.stdout);
    output.status.success()
        && (text.trim() == format!("'{name}' does not depend on any axioms")
            || text.trim()
                == format!("'{name}' depends on axioms: [propext, Classical.choice, Quot.sound]"))
}

fn require_toolchain() -> Result<()> {
    let pin = TOOLCHAIN.trim();
    let version = pin.split_once(":v").unwrap().1;
    let out = lean()
        .arg("--version")
        .output()
        .map_err(|e| format!("requires {pin} on PATH ({e})"))?;
    if !out.status.success()
        || !String::from_utf8_lossy(&out.stdout).starts_with(&format!("Lean (version {version},"))
    {
        return Err(format!("requires {pin} on PATH"));
    }
    Ok(())
}

/// Check a generated orbit proof independently. Failure to compile is an error.
pub fn verify_family(c: &crate::construction::Certificate) -> Result<bool> {
    require_toolchain()?;
    verify_generated(&c.lean_source()?, "family")
}

pub fn verify_questions(c: &crate::questions::Certificate) -> Result<bool> {
    require_toolchain()?;
    verify_generated(&c.lean_source()?, "questions")
}

pub fn verify_operator(c: &crate::operator::Certificate) -> Result<bool> {
    require_toolchain()?;
    verify_generated(&c.lean_source()?, "polynomial operator")
}

pub(crate) fn verify_draw_reduction(source: &str) -> Result<bool> {
    require_toolchain()?;
    verify_generated(source, "draw reduction")
}

/// Build the proof before looking for Lean. A certificate without an export
/// then gives the same error whether or not Lean is installed.
pub fn verify_goal(c: &crate::goal::Certificate) -> Result<bool> {
    let source = c.lean_source()?;
    require_toolchain()?;
    verify_generated(&source, "goal")
}

pub fn verify_goal_with_resources(
    c: &crate::goal::Certificate,
    limits: crate::goal::Resources,
) -> Result<bool> {
    let source = c.lean_source_with_resources(limits)?;
    require_toolchain()?;
    verify_generated(&source, "goal")
}

pub fn verify_reduction(c: &crate::reduction::Certificate) -> Result<bool> {
    require_toolchain()?;
    verify_generated(&c.lean_source()?, "reduction")
}

fn verify_generated(source: &str, kind: &str) -> Result<bool> {
    let output = check(source)?;
    if proved(&output, "certified") {
        return Ok(true);
    }
    Err(format!(
        "Lean could not verify {kind}: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

/// Require a kernel proof for either verdict. An unavailable or inconclusive
/// checker is an error, never a rejection or a fallback to native verification.
pub fn verify(c: &Certificate) -> Result<bool> {
    require_toolchain()?;
    let output = check(&source(c))?;
    if proved(&output, "certified") {
        return Ok(true);
    }
    let negative = instance(c) + "theorem rejected : ¬ Accept problem witness := by decide +kernel\n#print axioms rejected\n";
    if proved(&check(&negative)?, "rejected") {
        return Ok(false);
    }
    Err(format!(
        "Lean could not verify certificate: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

impl crate::reduction::Certificate {
    /// Export the quantified reduction for every rule, without running search.
    pub fn lean_source(&self) -> Result<String> {
        if !self.verify() {
            return Err("invalid reduction certificate".into());
        }
        let branches = self
            .branches
            .iter()
            .map(|[p, q]| format!("({p},{q})"))
            .collect::<Vec<_>>()
            .join(",");
        // Group the data to bound the depth of Lean's list elaboration.
        let groups = self
            .rules
            .chunks(48)
            .map(|chunk| {
                let rows = chunk
                    .iter()
                    .map(|rule| {
                        let [a, b] = rule.steps;
                        let [c, f] = rule.bases;
                        let [d, e] = &rule.strides;
                        format!("⟨{a},{b},{d},{c},{e},{f}⟩")
                    })
                    .collect::<Vec<_>>()
                    .join(",");
                format!("[{rows}]")
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let checker = include_str!("../lean/Reduction.lean");
        Ok(format!("{checker}
open Nietslov
def problem : System := [{branches}]
set_option maxRecDepth 8192
set_option maxHeartbeats 4000000
noncomputable def rules : List Rule := List.flatten [{groups}]
theorem certified : ∀ r ∈ rules, Reduces problem r := sound problem (by decide) rules (by decide +kernel)
#print axioms certified
"))
    }
}
