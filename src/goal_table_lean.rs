//! Lean proofs for finite questions answered from a table of partial
//! results. `lean/Table.lean` proves once that merging equal partial results
//! never changes a count, a sum or an optimum. An export states the question
//! in full and writes the table as one small function per choice. The kernel
//! checks that these functions are the table of that question, then runs them.
use super::{frontier, Domain, Graph, Id, Node};
use crate::{
    goal::{input::Problem, Answer, Goal},
    Int, Rational, Result,
};
use frontier::Measure;
use indexmap::IndexMap;
use std::{fmt::Write, rc::Rc};

const THEORY: &str = include_str!("../lean/Table.lean");
const LIMIT: &str = "Lean table limit";
const MISSING: &str = "factored search has no Lean export";
// One unit takes Lean about ten microseconds and a kilobyte. Trying a value
// costs eight units and one per step. Every choice also costs 32 units for
// each part of the question that is still open.
const WORK: usize = 1 << 20;
// Shared expressions are written out wherever they are used.
const SIZE: usize = 1 << 14;

#[derive(Clone)]
enum Term {
    Num(i128),
    Var(usize),
    Choice,       // the value given to the current variable
    Saved(usize), // a number carried from an earlier choice
    Binary(char, Rc<Term>, Rc<Term>),
    Power(Rc<Term>, u32),
}
type Sum = Vec<(i128, Term)>;

impl Term {
    fn any(&self, test: &impl Fn(&Term) -> bool) -> bool {
        test(self)
            || match self {
                Term::Binary(_, a, b) => a.any(test) || b.any(test),
                Term::Power(a, _) => a.any(test),
                _ => false,
            }
    }

    fn has(&self, j: usize) -> bool {
        self.any(&|t| matches!(t, Term::Var(i) if *i == j))
    }

    fn known(&self) -> bool {
        !self.any(&|t| matches!(t, Term::Var(_)))
    }

    fn size(&self) -> usize {
        1 + match self {
            Term::Binary(_, a, b) => a.size() + b.size(),
            Term::Power(a, _) => a.size(),
            _ => 0,
        }
    }

    // Replace leaves from left to right.
    fn map(&self, f: &mut impl FnMut(&Term) -> Option<Term>) -> Term {
        f(self).unwrap_or_else(|| match self {
            Term::Binary(op, a, b) => {
                let a = Rc::new(a.map(f));
                Term::Binary(*op, a, Rc::new(b.map(f)))
            }
            Term::Power(a, k) => Term::Power(Rc::new(a.map(f)), *k),
            t => t.clone(),
        })
    }

    fn value(&self, choice: i128, saved: &[i128]) -> Option<i128> {
        match self {
            Term::Num(z) => Some(*z),
            Term::Var(_) => None,
            Term::Choice => Some(choice),
            Term::Saved(i) => Some(saved[*i]),
            Term::Power(a, k) => a.value(choice, saved)?.checked_pow(*k),
            Term::Binary(op, a, b) => {
                let (a, b) = (a.value(choice, saved)?, b.value(choice, saved)?);
                match op {
                    '+' => a.checked_add(b),
                    '-' => a.checked_sub(b),
                    '*' => a.checked_mul(b),
                    '>' => Some(a.max(b)),
                    '<' => Some(a.min(b)),
                    _ => a.checked_rem_euclid(b),
                }
            }
        }
    }

    // The question as a reader writes it. `level` is the binding strength
    // of the surrounding operator.
    fn written(&self, level: u8) -> String {
        let (own, text) = match self {
            Term::Num(z) if *z < 0 => (0, z.to_string()),
            Term::Num(z) => (9, z.to_string()),
            Term::Var(j) => (9, format!("v{j}")),
            Term::Choice => (9, "v".into()),
            Term::Saved(i) => (9, format!("a{i}")),
            // Lean is slow to infer the type of an exponent.
            Term::Power(a, k) => (3, format!("{} ^ ({k} : Nat)", a.written(4))),
            Term::Binary(op @ ('>' | '<'), a, b) => (
                4,
                format!(
                    "{} {} {}",
                    if *op == '>' { "max" } else { "min" },
                    a.written(9),
                    b.written(9)
                ),
            ),
            Term::Binary(op, a, b) => {
                let own = if matches!(op, '+' | '-') { 1 } else { 2 };
                (
                    own,
                    format!("{} {op} {}", a.written(own), b.written(own + 1)),
                )
            }
        };
        if own < level {
            format!("({text})")
        } else {
            text
        }
    }

    // The same expression as data for the general theorem.
    fn data(&self) -> String {
        match self {
            Term::Num(z) => format!("(.num {})", literal(*z)),
            Term::Var(j) => format!("(.var {j})"),
            Term::Power(a, k) => format!("(.pow {} {k})", a.data()),
            Term::Binary(op, a, b) => {
                let op = match op {
                    '+' => "add",
                    '-' => "sub",
                    '*' => "mul",
                    '>' => "max",
                    '<' => "min",
                    _ => "mod",
                };
                format!("(.bin .{op} {} {})", a.data(), b.data())
            }
            Term::Choice | Term::Saved(_) => unreachable!(),
        }
    }

    // One step of the table, in the operations the kernel evaluates.
    fn code(&self) -> String {
        match self {
            Term::Num(z) => literal(*z),
            Term::Power(a, k) => format!("(Int.pow {} {k})", a.code()),
            Term::Binary(op, a, b) => {
                let op = match op {
                    '+' => "Int.add",
                    '-' => "Int.sub",
                    '*' => "Int.mul",
                    '>' => "max",
                    '<' => "min",
                    _ => "Int.emod",
                };
                format!("({op} {} {})", a.code(), b.code())
            }
            t => t.written(9),
        }
    }
}

fn literal(z: i128) -> String {
    if z < 0 {
        format!("({z})")
    } else {
        z.to_string()
    }
}

fn plus(a: Term, c: i128, b: Term) -> Term {
    let b = Term::Binary('*', Rc::new(Term::Num(c)), Rc::new(b));
    Term::Binary('+', Rc::new(a), Rc::new(b))
}

struct Test {
    left: Term,
    op: &'static str,
    right: Term,
}

#[derive(Clone, Copy)]
enum Rel {
    Eq,
    Ne,
    Le,
}

// A comparison of `sum + rest` with zero.
#[derive(Clone)]
struct Row {
    rel: Rel,
    sum: Term,
    rest: Sum,
}

// `Nietslov.Table.linear`
fn linear(c: i128, t: &Term, sum: &mut i128, rest: &mut Vec<(i128, Term)>) -> Option<()> {
    match t {
        Term::Num(z) => *sum = sum.checked_add(c.checked_mul(*z)?)?,
        Term::Binary(op @ ('+' | '-'), a, b) => {
            let d = if *op == '+' { c } else { c.checked_neg()? };
            linear(d, b, sum, rest)?;
            linear(c, a, sum, rest)?;
        }
        Term::Binary('*', k, b) if matches!(**k, Term::Num(_)) => {
            let Term::Num(k) = **k else { unreachable!() };
            linear(c.checked_mul(k)?, b, sum, rest)?;
        }
        // Terms are collected from the last to the first.
        t => rest.push((c, t.clone())),
    }
    Some(())
}

impl Test {
    fn row(&self) -> Option<Row> {
        let (rel, mut sum, a, b) = match self.op {
            "=" => (Rel::Eq, 0, &self.left, &self.right),
            "!=" => (Rel::Ne, 0, &self.left, &self.right),
            "<" => (Rel::Le, 1, &self.left, &self.right),
            "<=" => (Rel::Le, 0, &self.left, &self.right),
            ">" => (Rel::Le, 1, &self.right, &self.left),
            _ => (Rel::Le, 0, &self.right, &self.left),
        };
        let mut rest = vec![];
        linear(-1, b, &mut sum, &mut rest)?;
        linear(1, a, &mut sum, &mut rest)?;
        rest.reverse();
        Some(Row {
            rel,
            sum: Term::Num(sum),
            rest,
        })
    }

    fn written(&self) -> String {
        let op = match self.op {
            "!=" => "≠",
            "<=" => "≤",
            ">=" => "≥",
            op => op,
        };
        let mut left = self.left.written(1);
        if self.left.known() && self.right.known() {
            left = format!("({left} : Int)");
        }
        format!("{left} {op} {}", self.right.written(1))
    }

    fn data(&self) -> String {
        let op = match self.op {
            "=" => "eq",
            "!=" => "ne",
            "<" => "lt",
            "<=" => "le",
            ">" => "gt",
            _ => "ge",
        };
        format!("⟨{}, .{op}, {}⟩", self.left.data(), self.right.data())
    }
}

enum Step {
    // The first three save a number for later choices.
    Force(Term),
    Within(Term, i128, i128),
    AtMost(Term, i128, i128),
    Finish(Rel, Term),
    Shift(Term),
}

struct Stage {
    axis: usize,
    saved: usize,
    steps: Vec<Step>,
    next: Vec<usize>,
}

struct Program {
    order: Vec<usize>,
    stages: Vec<Stage>,
    // What is still open at each stage, added up.
    width: usize,
    // The value of a completed choice, or none if a constant test fails.
    end: Option<i128>,
}

struct Total {
    count: Int,
    sum: Int,
    low: i128,
    high: i128,
}

struct Question<'a> {
    names: &'a [String],
    domains: Vec<&'a [i32]>,
    tests: Vec<Test>,
    target: Term,
}

// `Nietslov.Table.take`. Return the finished part, starting at `sum`.
fn take(
    j: usize,
    mut sum: Term,
    rest: &Sum,
    saved: &mut usize,
    steps: &mut Vec<Step>,
) -> (Term, Sum) {
    let mut open = vec![];
    for (c, t) in rest {
        if !t.has(j) {
            open.push((*c, t.clone()));
            continue;
        }
        let t = t.map(&mut |t| matches!(t,Term::Var(i) if *i==j).then_some(Term::Choice));
        if t.known() {
            sum = plus(sum, *c, t);
            continue;
        }
        // Keep evaluated numbers, never the choices they came from.
        let t = t.map(&mut |t| {
            (!matches!(t, Term::Num(_)) && t.known()).then(|| {
                steps.push(Step::Force(t.clone()));
                *saved += 1;
                Term::Saved(*saved - 1)
            })
        });
        open.push((*c, t));
    }
    (sum, open)
}

impl Question<'_> {
    // The least and greatest value of a sum of later choices.
    fn reach(&self, rest: &Sum) -> Option<Option<(i128, i128)>> {
        let (mut low, mut high) = (0i128, 0i128);
        for (c, t) in rest {
            let Term::Var(j) = t else { return Some(None) };
            let ends = |v: Option<&i32>| c.checked_mul(i128::from(*v?));
            let xs = self.domains[*j];
            let (a, b) = (ends(xs.iter().min())?, ends(xs.iter().max())?);
            low = low.checked_add(a.min(b))?;
            high = high.checked_add(a.max(b))?;
        }
        Some(Some((low, high)))
    }

    fn compile(&self, order: &[usize]) -> Option<Program> {
        let mut rows = self
            .tests
            .iter()
            .map(Test::row)
            .collect::<Option<Vec<_>>>()?;
        let (mut base, mut gain) = (0, vec![]);
        linear(1, &self.target, &mut base, &mut gain)?;
        gain.reverse();
        let mut stages = vec![];
        let (mut count, mut width) = (0, 0);
        let size = |sum: &Sum| sum.iter().map(|(_, t)| t.size()).sum::<usize>();
        for &j in order {
            width += rows.iter().map(|r| 1 + size(&r.rest)).sum::<usize>() + size(&gain);
            let mut saved = count;
            let mut steps = vec![];
            let mut open = vec![];
            for row in rows {
                if !row.rest.iter().any(|(_, t)| t.has(j)) {
                    open.push(row);
                    continue;
                }
                let (sum, rest) = take(j, row.sum, &row.rest, &mut saved, &mut steps);
                if rest.is_empty() {
                    steps.push(Step::Finish(row.rel, sum));
                    continue;
                }
                steps.push(match (row.rel, self.reach(&rest)?) {
                    (Rel::Eq, Some((a, b))) => Step::Within(sum, -b, -a),
                    (Rel::Le, Some((a, b))) => Step::AtMost(sum, -b, -a),
                    _ => Step::Force(sum),
                });
                open.push(Row {
                    rel: row.rel,
                    sum: Term::Saved(saved),
                    rest,
                });
                saved += 1;
            }
            if gain.iter().any(|(_, t)| t.has(j)) {
                let sum;
                (sum, gain) = take(j, Term::Num(0), &gain, &mut saved, &mut steps);
                steps.push(Step::Shift(sum));
            }
            // Number what remains in the order in which it is stored.
            let mut next = vec![];
            let mut pass = |t: &Term| {
                t.map(&mut |t| {
                    let Term::Saved(i) = t else { return None };
                    next.push(*i);
                    Some(Term::Saved(next.len() - 1))
                })
            };
            for row in &mut open {
                row.sum = pass(&row.sum);
                row.rest.iter_mut().for_each(|(_, t)| *t = pass(t));
            }
            gain.iter_mut().for_each(|(_, t)| *t = pass(t));
            stages.push(Stage {
                axis: j,
                saved: count,
                steps,
                next,
            });
            rows = open;
            count = stages.last()?.next.len();
        }
        // Only constants are left.
        let total = |start: i128, rest: &Sum| {
            rest.iter().try_fold(start, |v, (c, t)| {
                v.checked_add(c.checked_mul(t.value(0, &[])?)?)
            })
        };
        let mut holds = true;
        for row in &rows {
            holds &= row.rel.holds(total(row.sum.value(0, &[])?, &row.rest)?);
        }
        let value = total(base, &gain)?;
        Some(Program {
            order: order.to_vec(),
            stages,
            width,
            end: holds.then_some(value),
        })
    }

    // Visit every partial result once. Give up beyond `limit` units.
    fn run(&self, program: &Program, limit: usize) -> Option<(usize, Option<Total>)> {
        let mut spent = Some(program.width.checked_mul(32)?).filter(|&n| n <= limit)?;
        let one = Total {
            count: Int::from(1),
            sum: Int::ZERO,
            low: 0,
            high: 0,
        };
        let mut states = IndexMap::from([(Vec::new(), one)]);
        for stage in &program.stages {
            let mut next = IndexMap::<Vec<i128>, Total>::new();
            let xs = self.domains[stage.axis];
            spent = states
                .len()
                .checked_mul(xs.len() * (8 + stage.steps.len()))
                .and_then(|n| spent.checked_add(n))
                .filter(|&n| n <= limit)?;
            for (state, total) in &states {
                'choice: for &x in xs {
                    let mut saved = state.clone();
                    let mut gain = 0;
                    for step in &stage.steps {
                        let (Step::Force(t)
                        | Step::Within(t, ..)
                        | Step::AtMost(t, ..)
                        | Step::Finish(_, t)
                        | Step::Shift(t)) = step;
                        let v = t.value(x.into(), &saved)?;
                        match *step {
                            Step::Force(_) => saved.push(v),
                            Step::Within(_, a, b) if (a..=b).contains(&v) => saved.push(v),
                            Step::AtMost(_, a, b) if v <= b => saved.push(v.max(a)),
                            Step::Finish(rel, _) if rel.holds(v) => (),
                            Step::Shift(_) => gain = v,
                            _ => continue 'choice,
                        }
                    }
                    let key = stage.next.iter().map(|&i| saved[i]).collect();
                    let new = Total {
                        count: total.count.clone(),
                        sum: &total.sum + &total.count * gain,
                        low: total.low.checked_add(gain)?,
                        high: total.high.checked_add(gain)?,
                    };
                    match next.get_mut(&key) {
                        Some(t) => {
                            t.count += new.count;
                            t.sum += new.sum;
                            t.low = t.low.min(new.low);
                            t.high = t.high.max(new.high);
                        }
                        None => drop(next.insert(key, new)),
                    }
                }
            }
            states = next;
        }
        let total = match (states.pop(), program.end) {
            (Some((_, t)), Some(v)) => Some(Total {
                sum: t.sum + &t.count * v,
                low: t.low.checked_add(v)?,
                high: t.high.checked_add(v)?,
                count: t.count,
            }),
            _ => None,
        };
        Some((spent, total))
    }

    fn plan(&self, orders: &[Vec<usize>]) -> Result<(Program, Option<Total>)> {
        let mut limit = WORK;
        let mut best = None;
        for order in orders {
            let Some(program) = self.compile(order) else {
                continue;
            };
            if let Some((spent, total)) = self.run(&program, limit) {
                limit = spent.saturating_sub(1);
                best = Some((program, total));
            }
        }
        best.ok_or_else(|| LIMIT.into())
    }

    fn used(&self, j: usize) -> bool {
        let tests = self.tests.iter().flat_map(|t| [&t.left, &t.right]);
        tests.chain([&self.target]).any(|t| t.has(j))
    }

    fn conditions(&self) -> String {
        let only = |t: &Test| format!("  only ({}) <|\n", t.written());
        self.tests.iter().map(only).collect()
    }

    // The question asked of a single choice.
    fn point(&self) -> String {
        let n = self.domains.len();
        let names = (0..n).map(|j| format!(" v{j}")).collect::<String>();
        let inside = |j: usize| format!("  only (v{j} ∈ {:?}) <|\n", self.domains[j]);
        format!(
            "def gives ({} : Int) : List Int :=\n{}{}  [{}]\n",
            names.trim(),
            (0..n).map(inside).collect::<String>(),
            self.conditions(),
            self.target.written(0)
        )
    }

    // The question in full, the same question as data, and its table.
    fn emit(&self, program: &Program) -> String {
        let mut lists = IndexMap::new();
        let mut out = String::new();
        let list = self
            .domains
            .iter()
            .map(|&xs| {
                let next = lists.len();
                *lists.entry(xs).or_insert_with(|| {
                    writeln!(out, "def d{next} : List Int := {xs:?}").unwrap();
                    next
                })
            })
            .collect::<Vec<_>>();
        // Lean would otherwise compile it, which is slow and never used.
        out += "noncomputable def output : List Int :=\n";
        for (j, name) in self.names.iter().enumerate() {
            let hide = if self.used(j) { "" } else { "_" };
            let note = if *name == format!("v{j}") {
                String::new()
            } else {
                format!(" -- {name}")
            };
            writeln!(
                out,
                "  d{}.flatMap fun ({hide}v{j} : Int) =>{note}",
                list[j]
            )
            .unwrap();
        }
        writeln!(out, "{}  [{}]", self.conditions(), self.target.written(0)).unwrap();
        let mut boxed = |name, order: &mut dyn Iterator<Item = usize>| {
            let axes = order.map(|j| format!("({j}, d{})", list[j]));
            let axes = axes.collect::<Vec<_>>().join(", ");
            writeln!(out, "def {name} : Box := [{axes}]").unwrap();
        };
        boxed("box", &mut (0..self.names.len()));
        boxed("order", &mut program.order.iter().copied());
        let tests = self.tests.iter().map(Test::data).collect::<Vec<_>>();
        writeln!(out, "def tests : List Test := [{}]", tests.join(",\n  ")).unwrap();
        writeln!(out, "def target : Term := {}", self.target.data()).unwrap();
        out += "section\nvariable {α : Type} (s : Summary α)\n";
        let n = program.stages.len();
        let end = program
            .end
            .map_or("s.none".into(), |v| format!("s.one {}", literal(v)));
        writeln!(out, "noncomputable def w{n} : α := {end}").unwrap();
        for (i, stage) in program.stages.iter().enumerate().rev() {
            let saved = (0..stage.saved)
                .map(|i| format!(" a{i}"))
                .collect::<String>();
            let params = if saved.is_empty() {
                saved
            } else {
                format!(" ({} : Int)", saved.trim())
            };
            let v = if self.used(stage.axis) { "v" } else { "_" };
            write!(
                out,
                "noncomputable def w{i}{params} : α := s.over d{} fun {v} =>",
                list[stage.axis]
            )
            .unwrap();
            let mut next = stage.saved;
            for step in &stage.steps {
                let mut bind = |head: String| {
                    next += 1;
                    format!("{head} fun a{} =>", next - 1)
                };
                let text = match step {
                    Step::Force(t) => bind(format!("force {}", t.code())),
                    Step::Within(t, a, b) => bind(format!(
                        "within s.none {} {} {}",
                        t.code(),
                        literal(*a),
                        literal(*b)
                    )),
                    Step::AtMost(t, a, b) => bind(format!(
                        "atMost s.none {} {} {}",
                        t.code(),
                        literal(*a),
                        literal(*b)
                    )),
                    Step::Finish(rel, t) => format!(
                        "{} s.none {} <|",
                        match rel {
                            Rel::Eq => "ifZero",
                            Rel::Ne => "ifNonzero",
                            Rel::Le => "ifNonpos",
                        },
                        t.code()
                    ),
                    Step::Shift(t) => format!("s.shift {} <|", t.code()),
                };
                write!(out, "\n  {text}").unwrap();
            }
            let args = stage
                .next
                .iter()
                .map(|i| format!(" a{i}"))
                .collect::<String>();
            writeln!(out, "\n  w{} s{args}", i + 1).unwrap();
        }
        out + "theorem steps : entry s order tests target = w0 s := rfl\nend\n\
            theorem reads : output = outputs box tests target := rfl\n"
    }
}

impl Rel {
    fn holds(self, z: i128) -> bool {
        match self {
            Rel::Eq => z == 0,
            Rel::Ne => z != 0,
            Rel::Le => z <= 0,
        }
    }
}

impl Graph {
    fn written_out(&self, id: Id, room: &mut usize) -> Result<Term> {
        *room = room.checked_sub(1).ok_or(LIMIT)?;
        let term = match self.nodes[id] {
            Node::Var(j) => return Ok(Term::Var(j)),
            Node::Num(z) => return Ok(Term::Num(z)),
            Node::Power(a, k) => Term::Power(self.written_out(a, room)?.into(), k),
            Node::Binary(op @ ('+' | '-' | '*' | '<' | '>' | '%'), a, b) => Term::Binary(
                op,
                self.written_out(a, room)?.into(),
                self.written_out(b, room)?.into(),
            ),
            _ => return Err(MISSING.into()),
        };
        // No choice settles a constant, so write its value.
        Ok(match term.known() {
            true => Term::Num(term.value(0, &[]).ok_or(LIMIT)?),
            false => term,
        })
    }

    pub(in crate::goal) fn table_proof(&self, p: &Problem, answer: &Answer) -> Result<String> {
        let all = self.question(p, &self.pairs(), p.task != Goal::Count)?;
        let (question, program, total) = &all;
        let total = total.as_ref();
        let count = total.map_or(Int::ZERO, |t| t.count.clone());
        let wrong = || "answer does not follow".to_string();
        let mut source = format!(
            "{THEORY}\nset_option maxHeartbeats 4000000\nset_option maxRecDepth 100000\nopen Nietslov.Table\n"
        );
        let value = |value: String| Answer::Value { value };
        // The first line of a proof fixes the numbers that the table gives.
        let (claim, proof, expected) = match (p.task, self.measure) {
            (Goal::Count, _) => (
                format!("output.length = {count}"),
                format!("count {}", table("", "counting")),
                Answer::Count {
                    count: count.to_string(),
                },
            ),
            (_, Some(Measure::Probability(first))) => {
                let (given, plan, whole) = self.question(p, &self.rows[..first], false)?;
                let whole = whole.ok_or_else(wrong)?.count;
                writeln!(source, "namespace Given\n{}end Given", given.emit(&plan)).unwrap();
                let q = Rational::new(count.clone(), whole.clone());
                (
                    format!("Given.output ≠ [] ∧ (output.length : Rat) / Given.output.length = {q}"),
                    format!(
                        "ratio (b := {whole}) (a := {count}) (count {})\n    (count {}) (by decide) (by decide +kernel)",
                        table("Given.", "counting"),
                        table("", "counting")
                    ),
                    value(q.to_string()),
                )
            }
            (_, Some(measure)) => {
                let sum = total.map_or(Int::ZERO, |t| t.sum.clone());
                let both = format!(
                    "(total_sum (n := {count}) (z := {sum}) {})",
                    table("", "summing")
                );
                if matches!(measure, Measure::Sum) {
                    (
                        format!("output.sum = {sum}"),
                        format!("{both}.2"),
                        value(sum.to_string()),
                    )
                } else {
                    let whole = total.ok_or_else(wrong)?.count.clone();
                    let q = Rational::new(sum, whole);
                    (
                        format!("output ≠ [] ∧ (output.sum : Rat) / output.length = {q}"),
                        format!("mean {both} (by decide) (by decide +kernel)"),
                        value(q.to_string()),
                    )
                }
            }
            (task, None) => {
                let Some(total) = total else {
                    if !self.witness {
                        return Err(wrong());
                    }
                    source += &question.emit(program);
                    return finish(
                        source,
                        "output = []",
                        &format!(
                            "List.eq_nil_of_length_eq_zero (count {})",
                            table("", "counting")
                        ),
                        (Answer::Empty == *answer).then_some(()).ok_or_else(wrong),
                    );
                };
                let (name, up, best, bound) = if task == Goal::Maximum {
                    ("largest", true, total.high, "a ≤ ")
                } else {
                    ("smallest", false, total.low, "a ≥ ")
                };
                let summary = format!("(extreme {up})");
                let best_text = literal(best);
                let bound = format!("∀ a ∈ output, {bound}{best_text}");
                let proof = format!("{name} {}", table("", &summary));
                if self.witness {
                    self.check_example(p, answer)?;
                    let Answer::Extremum { example, .. } = answer else {
                        return Err(wrong());
                    };
                    let point = p
                        .vars
                        .iter()
                        .map(|name| example.get(name)?.parse().ok())
                        .collect::<Option<Vec<i128>>>()
                        .ok_or_else(wrong)?;
                    source += &question.point();
                    let at = point.iter().map(|&z| format!(" {}", literal(z)));
                    let at = at.collect::<String>();
                    (
                        format!("gives{at} = [{best}] ∧ {bound}"),
                        format!(
                            "⟨by decide +kernel, ({proof} : {best_text} ∈ output ∧ {bound}).2⟩"
                        ),
                        super::assignment(p, best, &point, None),
                    )
                } else {
                    (
                        format!("{best_text} ∈ output ∧ {bound}"),
                        proof,
                        value(best.to_string()),
                    )
                }
            }
        };
        source += &question.emit(program);
        finish(
            source,
            &claim,
            &proof,
            (expected == *answer).then_some(()).ok_or_else(wrong),
        )
    }

    // Every comparison, including those between all of the distinct terms.
    fn pairs(&self) -> Vec<frontier::Row> {
        let mut rows = self.rows.clone();
        for (i, &a) in self.distinct.iter().enumerate() {
            rows.extend(self.distinct[i + 1..].iter().map(|&b| (a, "!=", b)));
        }
        rows
    }

    fn question<'a>(
        &'a self,
        p: &'a Problem,
        rows: &[frontier::Row],
        valued: bool,
    ) -> Result<(Question<'a>, Program, Option<Total>)> {
        let mut room = SIZE;
        let mut write = |id| self.written_out(id, &mut room);
        let valued = valued && !matches!(self.measure, Some(Measure::Probability(_)));
        let question = Question {
            names: &p.vars,
            domains: self
                .domains
                .iter()
                .map(|d| match d {
                    Domain::Finite(xs) => Ok(xs.as_slice()),
                    _ => Err(MISSING.to_string()),
                })
                .collect::<Result<_>>()?,
            tests: rows
                .iter()
                .map(|&(a, op, b)| {
                    let (left, right) = match (write(a)?, write(b)?) {
                        // One of the readers keeps `a = b` as `a - b = 0`.
                        (Term::Binary('-', a, b), Term::Num(0)) => {
                            (Rc::unwrap_or_clone(a), Rc::unwrap_or_clone(b))
                        }
                        both => both,
                    };
                    Ok(Test { left, op, right })
                })
                .collect::<Result<_>>()?,
            target: if valued {
                write(self.target)?
            } else {
                Term::Num(1)
            },
        };
        let (program, total) = question.plan(&frontier::orders(self, rows, valued))?;
        Ok((question, program, total))
    }
}

// The table of one question, evaluated by the kernel for one summary.
fn table(name: &str, summary: &str) -> String {
    format!("{name}reads (by decide +kernel) (({name}steps {summary}).trans (by decide +kernel))")
}

fn finish(source: String, claim: &str, proof: &str, follows: Result<()>) -> Result<String> {
    follows?;
    Ok(format!(
        "{source}theorem certified : {claim} :=\n  {proof}\n#print axioms certified\n"
    ))
}
