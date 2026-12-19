//! Recover observations in a coherent basis before doing any algebra.
//! The query fixes the basis. Every recorded equality keeps its dimensions.
use super::{theory, Problem, Q, THEORY_TYPES};
use crate::{goal::Clause, polynomial, Result};
use num_traits::One;
use serde_json::json;
use std::{collections::BTreeMap, sync::LazyLock};

const BAD: &str = "invalid measurement";
const ROLE: &str = "missing or ambiguous measurement role";
const UNITS: &str = "missing or incompatible units";

/// Fields with a physical dimension. The units here denote dimensions,
/// not defaults for missing measurements.
pub const MEASURE_TYPES: &[&str] = &[
    "Point(x:m,y:m)",
    "Segment(start.x:m,start.y:m,end.x:m,end.y:m,length:m)",
    "Motion(distance:m,time:s,speed:m/s)",
    "Rectangle(width:m,height:m,area:m^2,perimeter:m)",
    "Square(side:m,area:m^2,perimeter:m)",
    "RightTriangle(a:m,b:m,hypotenuse:m,area:m^2)",
    "Triangle(base:m,height:m,area:m^2)",
    "Box(width:m,height:m,depth:m,volume:m^3,surface:m^2)",
    "Parallelogram(base:m,height:m,area:m^2)",
    "Trapezoid(base:m,top:m,height:m,area:m^2)",
    "Rhombus(diagonal:m,other:m,side:m,area:m^2,perimeter:m)",
    "Cube(side:m,volume:m^3,surface:m^2)",
    "Prism(baseArea:m^2,height:m,volume:m^3)",
    "Pyramid(baseArea:m^2,height:m,volume:m^3)",
    "Circle(radius:m,diameter:m,areaOverPi:m^2,circumferenceOverPi:m)",
    "Cylinder(radius:m,height:m,volumeOverPi:m^3,surfaceOverPi:m^2)",
    "Sphere(radius:m,diameter:m,volumeOverPi:m^3,surfaceOverPi:m^2)",
    "Cone(radius:m,height:m,volumeOverPi:m^3)",
    "Density(mass:kg,volume:m^3,density:kg/m^3)",
    "Flow(volume:m^3,time:s,rate:m^3/s)",
];

/// Spelling, axis (length, time, mass), exponent, numerator and denominator
/// of the exact scale of the underlying first-power unit in metres, seconds
/// or kilograms. Litres and millilitres denote cubes.
pub const MEASURE_UNITS: &[(&str, usize, i32, i32, i32)] = &[
    (
        "mm millimeter millimeters millimetre millimetres",
        0,
        1,
        1,
        1000,
    ),
    (
        "cm centimeter centimeters centimetre centimetres",
        0,
        1,
        1,
        100,
    ),
    ("dm decimeter decimeters decimetre decimetres", 0, 1, 1, 10),
    ("m meter meters metre metres", 0, 1, 1, 1),
    (
        "km kilometer kilometers kilometre kilometres",
        0,
        1,
        1000,
        1,
    ),
    ("in inch inches", 0, 1, 127, 5000),
    ("ft foot feet", 0, 1, 381, 1250),
    ("yd yard yards", 0, 1, 1143, 1250),
    ("mi mile miles", 0, 1, 201168, 125),
    ("L l liter liters litre litres", 0, 3, 1, 10),
    (
        "mL ml milliliter milliliters millilitre millilitres",
        0,
        3,
        1,
        100,
    ),
    ("s sec second seconds", 1, 1, 1, 1),
    ("min minute minutes", 1, 1, 60, 1),
    ("h hr hour hours", 1, 1, 3600, 1),
    ("mg milligram milligrams", 2, 1, 1, 1000000),
    ("g gram grams", 2, 1, 1, 1000),
    ("kg kilogram kilograms", 2, 1, 1, 1),
];

type Dimension = [i32; 3];
#[derive(Clone)]
struct Unit {
    dim: Dimension,
    basis: [Q; 3],
}
impl Unit {
    fn parse(name: &str) -> Result<Self> {
        let mut u = Self {
            dim: [0; 3],
            basis: std::array::from_fn(|_| Q::one()),
        };
        let (top, bottom) = name
            .split_once('/')
            .or_else(|| name.split_once(" per "))
            .map_or((name, None), |(a, b)| (a, Some(b)));
        u.include(top.trim(), 1)?;
        if let Some(b) = bottom {
            u.include(b.trim(), -1)?;
        }
        Ok(u)
    }
    fn include(&mut self, atom: &str, sign: i32) -> Result<()> {
        let (s, power) = if let Some(s) = atom
            .strip_prefix("square ")
            .or_else(|| atom.strip_suffix("^2"))
            .or_else(|| atom.strip_suffix('²'))
        {
            (s, 2)
        } else if let Some(s) = atom
            .strip_prefix("cubic ")
            .or_else(|| atom.strip_suffix("^3"))
            .or_else(|| atom.strip_suffix('³'))
        {
            (s, 3)
        } else {
            (atom, 1)
        };
        let &(_, axis, degree, n, d) = MEASURE_UNITS
            .iter()
            .find(|(names, ..)| names.split_whitespace().any(|a| a == s))
            .ok_or(UNITS)?;
        if self.dim[axis] != 0 || (power != 1 && (axis != 0 || degree != 1)) {
            return Err(UNITS.into());
        }
        self.dim[axis] = sign * degree * power;
        self.basis[axis] = Q::new(n.into(), d.into());
        Ok(())
    }
    fn conversion(&self, to: &Self) -> Q {
        (0..3)
            .filter(|&i| self.dim[i] != 0)
            .map(|i| (&self.basis[i] / &to.basis[i]).pow(self.dim[i]))
            .product()
    }
}

// An omitted result unit is recoverable only when one consistent
// basis is present. No default metre or second can enter the answer.
#[derive(Default)]
struct Observed {
    physical: Option<bool>,
    axes: [Option<Q>; 3],
}
impl Observed {
    fn include(&mut self, unit: Option<&Unit>) -> Result<()> {
        if self
            .physical
            .replace(unit.is_some())
            .is_some_and(|p| p != unit.is_some())
        {
            return Err(UNITS.into());
        }
        if let Some(u) = unit {
            for (i, p) in u.dim.iter().enumerate() {
                if *p != 0
                    && self.axes[i]
                        .replace(u.basis[i].clone())
                        .is_some_and(|q| q != u.basis[i])
                {
                    return Err(UNITS.into());
                }
            }
        }
        Ok(())
    }
    fn label(&self, dim: Dimension) -> Result<String> {
        let mut result = String::new();
        for sign in [1, -1] {
            for (i, p) in dim.iter().enumerate().filter(|(_, p)| p.signum() == sign) {
                let base = self.axes[i].as_ref().ok_or(UNITS)?;
                let (names, ..) = MEASURE_UNITS
                    .iter()
                    .find(|&&(_, axis, d, n, k)| {
                        axis == i && d == 1 && Q::new(n.into(), k.into()) == *base
                    })
                    .ok_or(UNITS)?;
                if sign < 0 {
                    result.push('/')
                }
                result += names.split_whitespace().next().unwrap();
                if p.abs() != 1 {
                    result += &format!("^{}", p.abs());
                }
            }
        }
        Ok(result)
    }
}

struct Schema {
    name: &'static str,
    label: String,
    slots: Vec<(&'static str, String, Option<Dimension>)>,
}

fn signature(s: &str) -> (&str, &str) {
    s.strip_suffix(')').unwrap().split_once('(').unwrap()
}

static SCHEMAS: LazyLock<Vec<Schema>> = LazyLock::new(|| {
    let mut schemas = Vec::new();
    for &def in THEORY_TYPES.iter().chain(super::OBJECT_TYPES) {
        let (name, fields) = signature(def.split('=').next().unwrap());
        let units = MEASURE_TYPES
            .iter()
            .map(|s| signature(s))
            .find(|x| x.0 == name)
            .map(|(_, x)| x);
        let mut slots = vec![];
        for field in units.unwrap_or(fields).split(',') {
            let (id, kind) = field.split_once(':').unwrap();
            let dim = units.map(|_| Unit::parse(kind).unwrap().dim);
            slots.push((id, phrase(id), dim));
        }
        if !slots.is_empty() {
            schemas.push(Schema {
                name,
                label: phrase(name),
                slots,
            })
        }
    }
    schemas
});

fn phrase(s: &str) -> String {
    let mut result = String::new();
    for c in s.chars() {
        if c.is_ascii_uppercase() && !result.is_empty() {
            result.push(' ');
        }
        result.push(c.to_ascii_lowercase());
    }
    result
}

impl Schema {
    fn slot(
        &self,
        label: &str,
        dim: Option<Dimension>,
    ) -> Result<(&'static str, Option<Dimension>)> {
        let label = match (self.name, label) {
            ("Rectangle", "length") => "height",
            ("Box", "length") => "depth",
            ("Square" | "Cube", "side length") => "side",
            ("Box" | "Cube", "surface area") => "surface",
            ("Motion", "average speed") => "speed",
            ("Motion", "duration") => "time",
            ("RightTriangle", "leg a") => "a",
            ("RightTriangle", "leg b") => "b",
            _ => label,
        };
        let mut slots = self
            .slots
            .iter()
            .filter(|(id, speech, _)| {
                (label.is_empty() && !id.ends_with("OverPi")) || *id == label || speech == label
            })
            .peekable();
        slots.peek().ok_or(ROLE)?;
        let mut possible = slots.filter(|(_, _, unit)| dim.is_none_or(|d| *unit == Some(d)));
        let &(name, _, dimension) = possible.next().ok_or(UNITS)?;
        if possible.next().is_some() || label.is_empty() && dim.is_none() {
            return Err(ROLE.into());
        }
        Ok((name, dimension))
    }
}

fn literal(s: &str) -> Result<(&str, Option<Unit>)> {
    let n = s
        .bytes()
        .take_while(|b| b.is_ascii_digit() || matches!(*b, b'.' | b'/' | b'-'))
        .count();
    let (a, t) = s.split_at(n);
    let b = a.strip_prefix('-').unwrap_or(a);
    if b.is_empty() || b.contains('-') || a.len() > 48 || !b.ends_with(|c: char| c.is_ascii_digit())
    {
        return Err(BAD.into());
    }
    polynomial::rational(&json!(a))?;
    let tail = t.trim();
    Ok((
        a,
        if tail.is_empty() {
            None
        } else {
            Some(Unit::parse(tail)?)
        },
    ))
}

fn question(target: &str) -> Result<(&str, Option<(&str, Unit)>)> {
    match target.split_once(" in ") {
        Some((role, unit)) => Ok((role.trim(), Some((unit, Unit::parse(unit)?)))),
        None => Ok((target.trim(), None)),
    }
}

struct Frame<'a> {
    source: &'a str,
    observed: Observed,
    output: Option<(&'a str, Unit)>,
    objects: BTreeMap<&'a str, &'static Schema>,
    theory: String,
    evidence: Vec<Clause>,
}
impl<'a> Frame<'a> {
    // Keep unit-bearing statements for replay and convert only the equations
    // consumed by the theory reader.
    fn record(&mut self, span: &str, statement: String, measured: Option<String>) {
        if !self.theory.is_empty() {
            self.theory.push_str("; ");
        }
        self.theory.push_str(&statement);
        let start = span.as_ptr() as usize - self.source.as_ptr() as usize;
        self.evidence.push(Clause {
            start,
            end: start + span.len(),
            statements: vec![measured.unwrap_or(statement)],
        });
    }
    fn declare(&mut self, span: &str, id: &'a str, kind: &str) -> Result<()> {
        if !id.starts_with(|c: char| c.is_ascii_alphabetic())
            || !id.bytes().all(|c| c.is_ascii_alphanumeric())
        {
            return Err(BAD.into());
        }
        let kind = match kind {
            "trip" | "journey" => "Motion",
            _ => kind,
        };
        let schema = SCHEMAS
            .iter()
            .find(|t| t.name == kind || t.label == kind)
            .ok_or("unknown measurement type")?;
        if self.objects.insert(id, schema).is_some() {
            return Err(BAD.into());
        }
        self.record(span, format!("{id}:{}", schema.name), None);
        Ok(())
    }
    fn resolve(&self, key: &str, dim: Option<Dimension>) -> Result<(String, Option<Dimension>)> {
        let (id, role) = match key.split_once('.') {
            Some((_, "")) => return Err(BAD.into()),
            Some(pair) => pair,
            None => (key, ""),
        };
        let schema = self.objects.get(id).ok_or(BAD)?;
        let (name, dimension) = schema.slot(role, dim)?;
        Ok((format!("{id}.{name}"), dimension))
    }
    fn observe(&mut self, span: &str, key: &str, data: &str) -> Result<()> {
        let (x, u) = literal(data)?;
        let (field, _) = self.resolve(key, u.as_ref().map(|u| u.dim))?;
        let rhs = match (&u, &self.output) {
            (Some(from), Some((_, to))) => {
                let scale = from.conversion(to);
                if scale.is_one() {
                    x.to_string()
                } else {
                    format!("({x})*({scale})")
                }
            }
            (_, None) => {
                self.observed.include(u.as_ref())?;
                x.to_string()
            }
            _ => return Err(UNITS.into()),
        };
        self.record(
            span,
            format!("{field}={rhs}"),
            u.map(|_| format!("{field}={data}")),
        );
        Ok(())
    }
    fn finish(mut self, span: &str, target: &str) -> Result<Problem> {
        let (name, dimension) = self.resolve(target, self.output.as_ref().map(|(_, u)| u.dim))?;
        self.record(
            span,
            format!("find {name}"),
            self.output
                .as_ref()
                .map(|(u, _)| format!("find {name} in {u}")),
        );
        if self.theory.len() + 7 > 1024 {
            return Err(super::LIMIT.into());
        }
        let mut p = theory::read(&self.theory, &mut None)?;
        p.unit = match self.output {
            Some((u, _)) => Some(u.to_string()),
            None if self.observed.physical == Some(true) => {
                Some(self.observed.label(dimension.ok_or(UNITS)?)?)
            }
            _ => None,
        };
        p.interpretation = Some(if p.unit.is_some() {
            let rows = self
                .evidence
                .iter()
                .flat_map(|c| &c.statements)
                .map(String::as_str)
                .collect::<Vec<_>>();
            let text = format!("Measure {}", rows.join("; "));
            if text.len() <= 1024 {
                text
            } else {
                self.source.to_owned()
            }
        } else {
            format!("Theory {}", self.theory)
        });
        p.clauses = self.evidence;
        Ok(p)
    }
}

pub(super) fn read(source: &str, body: &str) -> Result<Problem> {
    let (facts, query) = body.rsplit_once(';').ok_or(BAD)?;
    let (target, output) = question(query.trim().strip_prefix("find ").ok_or(BAD)?)?;
    let mut frame = Frame {
        source,
        output,
        observed: Observed::default(),
        objects: BTreeMap::new(),
        theory: String::new(),
        evidence: vec![],
    };
    for span in facts.split(';').map(str::trim) {
        if let Some((id, kind)) = span.split_once(':') {
            frame.declare(span, id.trim(), kind.trim())?;
        } else {
            let (left, right) = span.split_once('=').ok_or(BAD)?;
            let right = right.trim();
            if right.starts_with(|x: char| x.is_ascii_alphabetic()) {
                let (a, da) = frame.resolve(left.trim(), None)?;
                let (b, db) = frame.resolve(right, None)?;
                if da != db || frame.output.is_some() && da.is_none() {
                    return Err(UNITS.into());
                }
                frame.record(span, format!("{a}={b}"), None);
            } else {
                frame.observe(span, left.trim(), right)?;
            }
        }
    }
    frame.finish(query.trim(), target)
}

fn article(s: &str) -> &str {
    ["a ", "an ", "the ", "A ", "An ", "The "]
        .into_iter()
        .find_map(|prefix| s.strip_prefix(prefix))
        .unwrap_or(s)
}

fn english_observation(frame: &mut Frame<'_>, span: &str) -> Result<()> {
    let s = if span.starts_with("a = ") || span.starts_with("a of ") {
        span
    } else {
        article(span)
    };
    let at = s
        .find(|c: char| c.is_ascii_digit() || c == '-' || c == '.')
        .ok_or(BAD)?;
    let (left, mut value) = s.split_at(at);
    let mut label = left.trim_end();
    if label.is_empty() {
        for (adjective, field) in [
            (" wide", "width"),
            (" high", "height"),
            (" long", "length"),
            (" deep", "depth"),
        ] {
            if let Some(t) = value.strip_suffix(adjective) {
                label = field;
                value = t;
                break;
            }
        }
    } else {
        for suffix in [" of", " is", " ="] {
            if let Some(t) = label.strip_suffix(suffix) {
                label = t;
                break;
            }
        }
    }
    let id = if label.is_empty() {
        "X".to_string()
    } else {
        format!("X.{label}")
    };
    frame.observe(span, &id, value)
}

fn requested(s: &str) -> Option<&str> {
    let t = ["What is ", "Find ", "Calculate ", "Determine ", "Compute "]
        .into_iter()
        .find_map(|v| s.strip_prefix(v))?;
    Some(
        t.strip_prefix("its ")
            .or_else(|| t.strip_prefix("the "))
            .unwrap_or(t),
    )
}

// Never ask the solver to choose a reading. The entire statement must
// consist of a named object, its observations and a requested attribute.
pub(super) fn english(source: &str) -> Option<Problem> {
    let text = source.trim();
    let s = text.strip_suffix(['?', '.']).unwrap_or(text);
    let (kind, facts, query, target) = if let Some((object, q)) = s.split_once(". ") {
        let (kind, facts) = object
            .split_once(" has ")
            .or_else(|| object.split_once(" is "))?;
        (kind, facts, q, requested(q)?)
    } else {
        let (q, object) = s.split_once(" of ")?;
        let (kind, facts) = object.split_once(" with ")?;
        (kind, facts, q, requested(q)?)
    };
    let (field, output) = question(target).ok()?;
    if field.is_empty() {
        return None;
    }
    let mut frame = Frame {
        source,
        output,
        observed: Observed::default(),
        objects: BTreeMap::new(),
        theory: String::new(),
        evidence: vec![],
    };
    frame.declare(kind, "X", article(kind)).ok()?;
    for part in facts.split(" and ") {
        for span in part.split(", ") {
            english_observation(&mut frame, span).ok()?;
        }
    }
    frame.finish(query, &format!("X.{field}")).ok()
}
