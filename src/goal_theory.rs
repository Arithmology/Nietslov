//! Interpret a typed object as the simultaneous laws of its fields.
//! Public and local types use the same elaborator. No inverse rules.
use super::{model, Problem, LIMIT};
use crate::Result;
use std::collections::{BTreeMap, BTreeSet};

const INVALID: &str = "invalid theory";
/// Mathematical record declarations accepted by the Theory reader.
pub const THEORY_TYPES: &[&str] = &[
    "Rate(amount:real,time:positive,rate:real)=amount=time*rate",
    "Motion(distance:nonnegative,time:positive,speed:nonnegative)=distance=time*speed",
    "Work(amount:nonnegative,time:positive,rate:nonnegative)=amount=time*rate",
    "Purchase(quantity:nonnegative,price:nonnegative,cost:nonnegative)=cost=quantity*price",
    "Mixture(total:positive,part:nonnegative,fraction:nonnegative)=fraction<=1&part=total*fraction",
    "Change(before:positive,after:real,difference:real,percentChange:real)=difference=after-before&100*difference=before*percentChange",
    "Balance(initial:real,in:nonnegative,out:nonnegative,final:real)=final=initial+in-out",
    "Scale(original:positive,image:positive,factor:positive)=image=original*factor",
    "Point(x:real,y:real)",
    "Segment(start:Point,end:Point,length:nonnegative)=length^2=(start.x-end.x)^2+(start.y-end.y)^2",
    "Rectangle(width:positive,height:positive,area:positive,perimeter:positive)=area=width*height&perimeter=2*(width+height)",
    "Square(side:positive,area:positive,perimeter:positive)=area=side^2&perimeter=4*side",
    "RightTriangle(a:positive,b:positive,hypotenuse:positive,area:positive)=hypotenuse^2=a^2+b^2&area=a*b/2",
    "Triangle(base:positive,height:positive,area:positive)=area=base*height/2",
    "Box(width:positive,height:positive,depth:positive,volume:positive,surface:positive)=volume=width*height*depth&surface=2*(width*height+width*depth+depth*height)",
];

/// Automatically imported only when the name has no local declaration.
/// Adding mathematical vocabulary must not invalidate earlier local types.
pub const OBJECT_TYPES: &[&str] = &[
    "Parallelogram(base:positive,height:positive,area:positive)=area=base*height",
    "Trapezoid(base:positive,top:positive,height:positive,area:positive)=area=(base+top)*height/2",
    "Rhombus(diagonal:positive,other:positive,side:positive,area:positive,perimeter:positive)=4*side^2=diagonal^2+other^2&area=diagonal*other/2&perimeter=4*side",
    "Cube(side:positive,volume:positive,surface:positive)=volume=side^3&surface=6*side^2",
    "Prism(baseArea:positive,height:positive,volume:positive)=volume=baseArea*height",
    "Pyramid(baseArea:positive,height:positive,volume:positive)=volume=baseArea*height/3",
    "Circle(radius:positive,diameter:positive,areaOverPi:positive,circumferenceOverPi:positive)=diameter=2*radius&areaOverPi=radius^2&circumferenceOverPi=diameter",
    "Cylinder(radius:positive,height:positive,volumeOverPi:positive,surfaceOverPi:positive)=volumeOverPi=radius^2*height&surfaceOverPi=2*radius*(radius+height)",
    "Sphere(radius:positive,diameter:positive,volumeOverPi:positive,surfaceOverPi:positive)=diameter=2*radius&volumeOverPi=4*radius^3/3&surfaceOverPi=4*radius^2",
    "Cone(radius:positive,height:positive,volumeOverPi:positive)=volumeOverPi=radius^2*height/3",
    "Density(mass:positive,volume:positive,density:positive)=mass=volume*density",
    "Flow(volume:nonnegative,time:positive,rate:nonnegative)=volume=time*rate",
    "UniformChange(initial:real,final:real,duration:positive,rate:real)=final=initial+duration*rate",
    "WeightedMean(a:real,b:real,weightA:nonnegative,weightB:nonnegative,total:positive,mean:real)=total=weightA+weightB&total*mean=weightA*a+weightB*b",
    "Gap(first:real,second:real,gap:nonnegative)=gap^2=(first-second)^2",
    "Transfer(source:nonnegative,target:nonnegative,amount:nonnegative,remaining:nonnegative,result:nonnegative)=remaining=source-amount&result=target+amount",
    "PartWhole(part:nonnegative,remainder:nonnegative,whole:positive,fraction:nonnegative)=whole=part+remainder&part=whole*fraction",
    "Division(dividend:natural,divisor:natural,quotient:natural,remainder:natural)=divisor>remainder&dividend=divisor*quotient+remainder",
    "ArithmeticProgression(first:real,last:real,step:real,count:natural,total:real)=count>0&last=first+(count-1)*step&total=count*(first+last)/2",
    "Proportion(a:real,b:real,c:real,d:real)=b!=0&d!=0&a*d=b*c",
    "InverseVariation(x:positive,y:positive,constant:positive)=constant=x*y",
    "Affine(input:real,output:real,slope:real,intercept:real)=output=slope*input+intercept",
];

fn scalar(kind: &str) -> bool {
    matches!(
        kind,
        "real" | "nonnegative" | "positive" | "natural" | "integer"
    )
}

fn ident(s: &str) -> Result<&str> {
    let s = s.trim();
    if s.len() > 24
        || !s.starts_with(|x: char| x.is_ascii_alphabetic())
        || !s.bytes().all(|x| x.is_ascii_alphanumeric())
    {
        return Err(INVALID.into());
    }
    Ok(s)
}

#[derive(Clone)]
struct Kind<'a> {
    fields: &'a str,
    laws: Option<&'a str>,
    required: bool,
}

#[derive(Default)]
struct Theory<'a> {
    kinds: BTreeMap<&'a str, Kind<'a>>,
    fields: BTreeMap<String, &'a str>,
    facts: Vec<String>,
    instances: usize,
}

impl<'a> Theory<'a> {
    fn define(&mut self, s: &'a str, required: bool) -> Result<()> {
        let (name, rest) = s.split_once('(').ok_or(INVALID)?;
        let name = ident(name)?;
        let (fields, rest) = rest.split_once(')').ok_or(INVALID)?;
        let laws = match rest.trim() {
            "" => None,
            s => Some(s.strip_prefix('=').ok_or(INVALID)?),
        };
        if scalar(name)
            || self
                .kinds
                .insert(
                    name,
                    Kind {
                        fields,
                        laws,
                        required,
                    },
                )
                .is_some()
        {
            return Err(INVALID.into());
        }
        Ok(())
    }

    fn instantiate(&mut self, path: String, kind: &'a str, depth: usize) -> Result<()> {
        self.instances += 1;
        if depth > 8 || self.instances > 128 || path.len() > 24 {
            return Err(LIMIT.into());
        }
        if scalar(kind) {
            self.fields.insert(path, kind);
            return Ok(());
        }
        if !self.kinds.contains_key(kind) {
            static EXTRA: std::sync::LazyLock<Theory<'static>> = std::sync::LazyLock::new(|| {
                let mut t = Theory::default();
                for def in OBJECT_TYPES {
                    t.define(def, false).expect("invalid object type");
                }
                t
            });
            let (&key, definition) = EXTRA.kinds.get_key_value(kind).ok_or("unknown type")?;
            self.kinds.insert(key, definition.clone());
        }
        let record = self.kinds.get_mut(kind).unwrap();
        record.required = false;
        let (fields, laws) = (record.fields, record.laws);
        let mut keys = BTreeSet::new();
        for field in fields.split(',') {
            let (key, child) = field.split_once(':').ok_or(INVALID)?;
            let key = ident(key)?;
            if !keys.insert(key) {
                return Err(INVALID.into());
            }
            self.instantiate(format!("{path}_{key}"), ident(child)?, depth + 1)?;
        }
        if let Some(laws) = laws {
            for fact in laws.split('&') {
                self.fact(fact, &format!("{path}_"))?
            }
        }
        Ok(())
    }

    // Only the current object's leaves are visible inside its laws.
    // User identifiers exclude underscores, making this flattening injective.
    fn resolve(&self, mut s: &str, prefix: &str) -> Result<String> {
        let mut out = String::new();
        while !s.is_empty() {
            let c = s.as_bytes()[0];
            if c.is_ascii_alphabetic() {
                let n = s
                    .bytes()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == b'.')
                    .count();
                let (id, tail) = s.split_at(n);
                // Resolve only bindings here. The expression reader checks calls.
                if tail.trim_start().starts_with('(') && !id.contains('.') {
                    out.push_str(id);
                } else {
                    let key = format!("{prefix}{}", id.replace('.', "_"));
                    if !self.fields.contains_key(&key) {
                        return Err("unknown attribute".into());
                    }
                    out.push_str(&key);
                }
                s = tail;
            } else {
                if !c.is_ascii_digit()
                    && !c.is_ascii_whitespace()
                    && !b".()[]+-*/^,=<>!%".contains(&c)
                {
                    return Err(INVALID.into());
                }
                out.push(c as char);
                s = &s[1..];
            }
            if out.len() > 1024 {
                return Err(LIMIT.into());
            }
        }
        Ok(out)
    }

    fn fact(&mut self, s: &str, prefix: &str) -> Result<()> {
        if self.facts.len() >= 128 {
            return Err(LIMIT.into());
        }
        if !s.contains(['=', '<', '>']) {
            return Err(INVALID.into());
        }
        let row = self.resolve(s.trim(), prefix)?;
        self.facts.push(row);
        Ok(())
    }

    fn compile(&self, query: &str, axes: &[&str]) -> Result<String> {
        if self.fields.is_empty() || self.kinds.values().any(|k| k.required) {
            return Err(INVALID.into());
        }
        // Prefer literal observations, then orient one defining equality
        // per scalar. Dependencies are resolved before emitting each let.
        // Leave integrality, cycles and all competing equations intact.
        let mut definitions = BTreeMap::new();
        for symbolic in [false, true] {
            for (i, fact) in self.facts.iter().enumerate() {
                if fact.contains(['!', '<', '>']) {
                    continue;
                }
                let Some((a, b)) = fact.split_once('=') else {
                    continue;
                };
                for (id, rhs) in [(a.trim(), b.trim()), (b.trim(), a.trim())] {
                    if axes.contains(&id)
                        || !matches!(
                            self.fields.get(id),
                            Some(&("real" | "positive" | "nonnegative"))
                        )
                    {
                        continue;
                    }
                    if symbolic != rhs.bytes().any(|x| x.is_ascii_alphabetic()) {
                        continue;
                    }
                    if let std::collections::btree_map::Entry::Vacant(slot) = definitions.entry(id)
                    {
                        let deps = rhs
                            .split(|x: char| !x.is_ascii_alphanumeric() && x != '_')
                            .filter(|v| self.fields.contains_key(*v))
                            .collect::<BTreeSet<_>>();
                        if deps.contains(id) && !axes.is_empty() {
                            continue;
                        }
                        slot.insert((i, rhs, deps));
                        break;
                    }
                }
            }
        }
        let mut rows = vec![];
        let mut used = BTreeSet::new();
        let mut known = BTreeSet::new();
        let query = self.resolve(query.trim(), "")?;
        for (id, kind) in &self.fields {
            if !definitions.contains_key(id.as_str()) {
                rows.push(format!("{kind} {id}"));
            }
        }
        while !definitions.is_empty() {
            let ready = definitions
                .iter()
                .find(|(_, (_, _, deps))| deps.iter().all(|v| !definitions.contains_key(v)))
                .map(|(&id, _)| id);
            // Break a cycle by keeping a coordinate free. Its equation
            // remains among the constraints checked by the solver.
            let id = ready.unwrap_or_else(|| *definitions.first_key_value().unwrap().0);
            let (i, rhs, deps) = definitions.remove(id).unwrap();
            let kind = self.fields[id];
            let closed = deps.iter().all(|d| known.contains(d));
            // A guard on a free observation can refute a projected root.
            // Keep that coordinate until the possible values are known.
            if ready.is_none() || (axes.is_empty() && !closed && id == query && kind != "real") {
                rows.push(format!("{kind} {id}"));
                continue;
            }
            if closed {
                known.insert(id);
            }
            used.insert(i);
            rows.push(format!("let {id}={rhs}"));
            match kind {
                "positive" => rows.push(format!("{id}>0")),
                "nonnegative" => rows.push(format!("{id}>=0")),
                _ => {}
            }
        }
        for (i, fact) in self.facts.iter().enumerate() {
            if !used.contains(&i) {
                rows.push(fact.clone())
            }
        }
        rows.push(format!("find {query}"));
        let body = rows.join("; ");
        if body.len() + 6 > 1024 {
            return Err(LIMIT.into());
        }
        Ok(body)
    }
}

pub(super) fn expand(body: &str, axes: &[&str]) -> Result<String> {
    let (facts, goal) = body.rsplit_once(';').ok_or(INVALID)?;
    let query = goal.trim().strip_prefix("find ").ok_or(INVALID)?;
    static PRELUDE: std::sync::LazyLock<Theory<'static>> = std::sync::LazyLock::new(|| {
        let mut t = Theory::default();
        for kind in THEORY_TYPES {
            t.define(kind, false).expect("invalid built-in type");
        }
        t
    });
    let mut t = Theory {
        kinds: PRELUDE.kinds.clone(),
        ..Theory::default()
    };
    let mut keys = BTreeSet::new();
    for fact in facts.split(';').map(str::trim) {
        if let Some(rest) = fact.strip_prefix("let ").filter(|_| !axes.is_empty()) {
            let (id, expr) = rest.split_once('=').ok_or(INVALID)?;
            let id = ident(id)?;
            if !keys.insert(id) {
                return Err(INVALID.into());
            }
            let expr = t.resolve(expr, "")?;
            t.instantiate(id.into(), "real", 0)?;
            t.facts.push(format!("{id}={expr}"));
        } else if let Some(def) = fact.strip_prefix("type ") {
            t.define(def, true)?;
        } else if let Some((ids, kind)) = fact.split_once(':') {
            for id in ids.split(',') {
                let id = ident(id)?;
                if !keys.insert(id) {
                    return Err(INVALID.into());
                }
                t.instantiate(id.into(), ident(kind)?, 0)?;
            }
        } else {
            t.fact(fact, "")?;
        }
    }
    t.compile(query, axes)
}

pub(super) fn read(body: &str, deferred: &mut Option<String>) -> Result<Problem> {
    let body = expand(body, &[])?;
    let model = model::declared(&body);
    let text = format!("Model {body}");
    match model {
        Ok(mut p) => {
            p.interpretation = Some(text);
            Ok(p)
        }
        Err(e) => {
            *deferred = Some(text);
            Err(e)
        }
    }
}
