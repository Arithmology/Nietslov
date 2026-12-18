//! Can the same mathematical definition be executed in every direction?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

enum Control {
    Value(&'static str),
    Reject,
    Unresolved(&'static str),
}
use Control::{Reject, Unresolved, Value as Expected};

const CASES:&[(&str,Control)]=&[
    ("Theory R:Rectangle; R.width=7; R.height=3; find R.area",Expected("21")),
    ("Theory R:Rectangle; R.area=21; R.height=3; find R.width",Expected("7")),
    ("Theory R:Rectangle; R.perimeter=20; R.height=3; find R.area",Expected("21")),
    ("Theory R:Rectangle; R.area=21; R.perimeter=20; find R.width",Reject),
    ("Theory R:Rectangle; R.area=21; R.perimeter=20; find R.width^2+R.height^2",Expected("58")),
    ("Theory R:Rectangle; R.width=-7; R.height=-3; find R.area",Reject),
    ("Theory B:Box; B.volume=60; B.width=5; B.height=4; find B.surface",Expected("94")),
    ("Theory Q:Square; Q.area=49; find Q.side",Expected("7")),
    ("Theory T:RightTriangle; T.a=5; T.hypotenuse=13; find T.area",Expected("30")),
    ("Theory T:RightTriangle; T.a=5; T.b=12; find T.hypotenuse",Expected("13")),
    ("Theory D:Segment; D.start.x=7; D.start.y=3; D.end.x=4; D.end.y=7; find D.length",Expected("5")),
    ("Theory D:Segment; D.start.x=0; D.start.y=0; D.end.x=4; D.length=5; find D.end.y",Reject),
    ("Theory D:Segment; D.start.x=0; D.start.y=0; D.end.x=4; D.length=5; D.end.y>0; find D.end.y",Expected("3")),
    ("Theory A,B:Motion; A.time=2; A.distance=30; A.speed=B.speed; B.time=3; find B.distance",Expected("45")),
    ("Theory A,B:Motion; A.time=2; A.distance=30; A.speed=B.speed; B.distance=45; find B.time",Expected("3")),
    ("Theory M:Mixture; M.total=10; M.part=6; find M.fraction",Expected("3/5")),
    ("Theory M:Mixture; M.total=10; M.part=16; find M.fraction",Reject),
    ("Theory A,B,C:Mixture; A.total=8; B.total=4; A.fraction=1/4; B.fraction=1/2; C.part=A.part+B.part; C.total=A.total+B.total; find C.fraction",Expected("1/3")),
    ("Theory P:Purchase; P.price=3/2; P.cost=15; find P.quantity",Expected("10")),
    ("Theory C:Change; C.after=72; C.percentChange=-10; find C.before",Expected("80")),
    ("Theory B:Balance; B.initial=17; B.in=12; B.final=14; find B.out",Expected("15")),
    ("Theory A,B:Scale; A.factor=3; A.original=5; A.image=B.original; B.factor=2; find B.image",Expected("30")),
    ("Theory X:Rate; X.time=0; X.amount=5; find X.rate",Reject),
    ("Theory X:Work; X.time=5; X.amount=20; X.rate=5; find X.rate",Reject),
    ("Theory type Spring(extension:real,k:positive,force:real)=force=k*extension; S:Spring; S.force=21; S.k=3; find S.extension",Expected("7")),
    ("Theory type Spring(extension:real,k:positive,force:real)=force=k*extension; S:Spring; S.force=21; S.extension=7; find S.k",Expected("3")),
    ("Theory type Frame(outer:Rectangle,inner:Rectangle,margin:positive)=margin=outer.area-inner.area; F:Frame; F.outer.width=8; F.outer.height=7; F.inner.width=6; F.inner.height=5; find F.margin",Expected("26")),
    ("Theory type Cell(a:real,b:real)=a=b+3&b=2*a; C:Cell; find C.b",Expected("-6")),
    ("Theory type Cell(a:real,b:real)=a=b+3&b=a; C:Cell; find C.b",Reject),
    ("Theory type Port(x:real,y:real)=y=x*x; P:Port; P.y=16; find P.x",Reject),
    ("Theory type Port(x:positive,y:real)=y=x*x; P:Port; P.y=16; find P.x",Expected("4")),
    ("Theory type Port(x:positive,y:real)=y=x*x; A,B:Port; A.x=B.y; A.y=16; find B.x",Unresolved("2")),
    ("Theory type Packet(x:integer,y:real)=2*x=y; P:Packet; P.y=5; find P.x",Reject),
    ("Theory type Packet(x:integer,y:real)=2*x=y; P:Packet; P.y=6; find P.x",Expected("3")),
    ("Theory type Tagged(a:real)=a=x; x:real; x=5; T:Tagged; find T.a",Reject),
    ("Theory type Loop(a:Loop); L:Loop; find 1",Reject),
    ("Theory T:Triangle; T.area=18; T.base=12; find T.height",Expected("3")),
    ("Theory T:Triangle; T.area=18; T.base=12; T.height=-3; find T.height",Reject),
    ("Theory A,B,C,D,E:Purchase; A.price=1; B.price=2; C.price=3; D.price=4; E.price=5; A.quantity=2; B.quantity=A.quantity; C.quantity=B.quantity; D.quantity=C.quantity; E.quantity=D.quantity; find sum(A.cost,B.cost,C.cost,D.cost,E.cost)",Expected("30")),
    ("Theory A,B:Rectangle; A.width=4; A.height=2; B.width=3; B.height=-1; find A.area",Reject),
];

fn test(q: &str, expected: Option<&str>, prove: bool) -> Result<Value> {
    let d = discover(q, DEFAULT_BUDGET);
    let mut value = None;
    if let Some(c) = &d.certificate {
        if q.starts_with("Theory ") {
            let text = d
                .interpretation
                .as_deref()
                .ok_or("missing residual model")?;
            if !text.starts_with("Model ")
                || discover(text, d.work)
                    .certificate
                    .is_none_or(|copy| copy.answer != c.answer)
            {
                return Err(format!("model replay failed for {q}"));
            }
        }
        if c.problem != q || !c.verify() || (prove && !lean::verify_goal(c)?) {
            return Err(format!("invalid proof for {q}"));
        }
        value = match &c.answer {
            Answer::Value { value } | Answer::Determined { value, .. } => Some(value.as_str()),
            _ => return Err(format!("unexpected answer kind for {q}")),
        };
    }
    if value != expected {
        return Err(format!(
            "incorrect control for {q}: {value:?} {:?}",
            d.reason
        ));
    }
    Ok(
        json!({"problem":q,"interpretation":d.interpretation,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}),
    )
}

pub fn study() -> Result<Value> {
    let cases = CASES
        .iter()
        .map(|(q, control)| {
            let mut row = test(
                q,
                match control {
                    Expected(v) => Some(v),
                    _ => None,
                },
                true,
            )?;
            row["control"] = match control {
                Expected(v) => json!({"expected":v}),
                Reject => json!({"must_abstain":true}),
                Unresolved(v) => json!({"missed":v}),
            };
            Ok(row)
        })
        .collect::<Result<Vec<Value>>>()?;
    let mut generated = 0;
    for x in 1..=6 {
        for y in 1..=6 {
            let area = x * y;
            let per = 2 * (x + y);
            // Three directions. Equivalent simultaneous systems are run
            // independently and never supplied to a Theory request.
            for (givens, target, model, answer) in [
                (
                    format!("R.width={x}; R.height={y}"),
                    "area",
                    format!("w={x}; h={y}; find a"),
                    area,
                ),
                (
                    format!("R.area={area}; R.height={y}"),
                    "width",
                    format!("a={area}; h={y}; find w"),
                    x,
                ),
                (
                    format!("R.perimeter={per}; R.width={x}"),
                    "height",
                    format!("p={per}; w={x}; find h"),
                    y,
                ),
            ] {
                let theory = format!("Theory R:Rectangle; {givens}; find R.{target}");
                let simultaneous = format!("Model positive w,h,a,p; a=w*h; p=2*(w+h); {model}");
                for q in [&theory, &simultaneous] {
                    test(q, Some(&answer.to_string()), false)?;
                    generated += 1;
                }
            }
        }
    }
    let batch = || {
        Ok(CASES
            .iter()
            .map(|(q, _)| discover(q, DEFAULT_BUDGET).work)
            .sum::<usize>())
    };
    Ok(json!({"cases":cases,"generated":generated,"search":sample(5,batch)?}))
}
