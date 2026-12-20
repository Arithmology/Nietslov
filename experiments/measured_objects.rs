//! The same definitions must work in either direction and in different units.
use crate::{
    goal::{discover, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

// The controls are consulted only after construction. A blank expected value
// requires abstention, a blank unit denotes a dimensionless answer.
#[rustfmt::skip]
const CASES: &[(&str, &str, &str)] = &[
    ("Measure X:Rectangle; X.width=80 cm; X.area=4 m^2; find X.height in metres", "5", "metres"),
    ("Measure X:Square; X.area=900 cm²; find X.side in m", "3/10", "m"),
    ("Measure X:RightTriangle; X.a=3 m; X.b=400 cm; find X.hypotenuse in m", "5", "m"),
    ("Measure X:Motion; X.distance=15 km; X.time=30 min; find X.speed in km/h", "30", "km/h"),
    ("Measure X:Cube; X.volume=8 L; find X.side in cm", "20", "cm"),
    ("Measure X:Box; X.width=20 cm; X.height=40 cm; X.depth=0.1 m; find X.volume in litres", "8", "litres"),
    ("Theory X:Triangle; X.base=10; X.height=3; find X.area", "15", ""),
    ("Measure X:Flow; X.volume=15 litres; X.time=30 seconds; find X.rate in mL/s", "500", "mL/s"),
    ("Theory X:Trapezoid; X.base=4; X.top=8; X.height=3; find X.area", "18", ""),
    ("Theory X:Sphere; X.radius=3; find X.volumeOverPi", "36", ""),
    ("Measure X:Prism; X.baseArea=4 square metres; X.height=25 cm; find X.volume in cubic metres", "1", "cubic metres"),
    ("Measure X:Rectangle; X.width=5 ft; X.height=18 in; find X.area in square feet", "15/2", "square feet"),
    ("Measure A:Motion; A=3 km; A=20 min; find A in m/s", "5/2", "m/s"),
    ("Measure F:Flow; F=1.5 L/min; F=45 s; find F in mL", "1125", "mL"),
    ("Measure D:Density; D=3 kg; D=2 L; find D in g/cm^3", "3/2", "g/cm^3"),
    ("Measure A:Motion; B:Motion; A=3 km; A=20 min; B.speed=A.speed; B=12 km; find B.time in h", "4/3", "h"),
    ("Measure R:Rectangle; S:Square; R.area=S.area; R.width=2 m; R.height=8 m; find S.side in cm", "400", "cm"),
    ("Measure A:Cube; A.side=6 in; find A.surface in ft^2", "3/2", "ft^2"),
    ("Measure T:Triangle; T.base=12 cm; T.area=1.5 dm^2; find T.height in mm", "250", "mm"),
    ("Measure P:Pyramid; P=75 cm^2; P=200 mm; find P in L", "1/2", "L"),
    ("Measure R:Rhombus; R.diagonal=6 cm; R.other=8 cm; find R.side in cm", "5", "cm"),
    ("Measure T:Trapezoid; T.base=7 m; T.top=3 m; T.height=120 cm; find T in m^2", "6", "m^2"),
    ("Measure C:Circle; C.radius=10 cm; find C.areaOverPi in mm^2", "10000", "mm^2"),
    ("Measure C:Cylinder; C.radius=2 m; C.height=0.5 m; find C.volumeOverPi in m^3", "2", "m^3"),
    ("Theory A:Gap; A.first=-3; A.second=7; find A.gap", "10", ""),
    ("Theory W:WeightedMean; W.weightA=3; W.weightB=1; W.a=10; W.b=6; find W.mean", "9", ""),
    ("Theory P:PartWhole; P.fraction=0.2; P.remainder=16; find P.whole", "20", ""),
    ("Theory T:Transfer; T.source=100; T.target=40; T.remaining=T.result; find T.amount", "30", ""),
    ("Theory S:ArithmeticProgression; S.count=5; S.first=3; S.total=45; find S.step", "3", ""),
    ("Theory S:UniformChange; S.initial=3; S.duration=12; S.final=-3; find S.rate", "-1/2", ""),
    ("Theory I:InverseVariation; I.x=3; I.constant=21; find I.y", "7", ""),
    ("Theory A:Affine; A.input=5; A.output=11; A.intercept=1; find A.slope", "2", ""),
    ("Theory D:Division; D.divisor=4; D.quotient=3; D.remainder=1; find D.dividend", "13", ""),
    ("Theory P:Proportion; P.a=3; P.b=4; P.c=9; find P.d", "12", ""),
    ("Measure P:Parallelogram; P.base=3 cm; P.height=20 mm; find P.area in cm²", "6", "cm²"),
    ("Measure C:Cone; C.radius=3 m; C.height=5 m; find C.volumeOverPi in m^3", "15", "m^3"),
    ("A square has 4 m. Evaluate its area in m^2?", "", ""),
    ("A rectangle has width 3 cm and height 5 kg. Find the area in cm^2.", "", ""),
    ("Measure X:Square; X.side=3 cm; find X.area", "9", "cm^2"),
    ("A square has side 3 cm. Find its area in cm.", "", ""),
    ("A rectangle has a width of 5 but no height. Find the area.", "", ""),
    ("Measure A:Motion; B:Box; A.time=B.width; A=2 km; A=60 s; find A in m/s", "", ""),
    ("Measure A:Motion; A.distance=30; A.time=3 s; find A.speed in m/s", "", ""),
    ("Measure A:Motion; A=1 km; A=1 mi; A=1 h; find A in m/s", "", ""),
    ("Measure B:Box; B.width=5 cm; B.height=4 cm; find B in cm^3", "", ""),
    ("Theory T:Transfer; T.source=1; T.amount=2; T.target=3; find T.result", "", ""),
    ("Theory P:Proportion; P.a=2; P.b=0; P.c=3; P.d=0; find P.a", "", ""),
    ("Theory D:Division; D.divisor=3; D.remainder=3; D.quotient=6; find D.dividend", "", ""),
    ("Measure X:Rectangle; X.height=7 cm; X.width=4 cm; find X.area", "28", "cm^2"),
    ("Measure X:Rectangle; X.width=6 m; X.height=9 m; find X.perimeter", "30", "m"),
    ("Measure X:Motion; X.distance=35 km; X.time=0.5 h; find X.speed", "70", "km/h"),
    ("Measure X:Cube; X.side=25 cm; find X.volume in litres", "125/8", "litres"),
    ("Measure X:Square; X.area=1 m^2; find X.perimeter in mm", "4000", "mm"),
    ("Measure X:Square; X.area=4 m^2; X.perimeter=8 m; find X.side", "2", "m"),
    ("A circle has 3 m^2. Find its radius in m.", "", ""),
    ("A rectangle is 80 cm wide and 1 m long. Find its area.", "", ""),
    ("Measure X:Cube; X.volume=2 L; find X.side in cm", "", ""),
    ("A flow has 12 mL and 3. Evaluate its rate?", "", ""),
    ("A rectangle has a width of 1 cm. Find its height in cm if the area is 2.", "", ""),
    ("Measure C:Cylinder; C.radius=3 m; C.height=2 m; find C in m^3", "", ""),
    ("Model positive x; x^3=8; find x", "2", ""),
    ("Model nonnegative x; x^4=16; find x", "2", ""),
    ("Model positive x; x^3=1/8; find x", "1/2", ""),
    ("Theory type Port(x:positive,y:real)=y=x*x; A,B:Port; A.x=B.y; A.y=16; find B.x", "2", ""),
    ("Model positive x; (x-4)*(x^2+2*x+8)=0; find x", "4", ""),
    ("Model real x; (x-4)*(x^2+2*x+8)=0; find x", "", ""),
    ("Model nonnegative x; x^2*(x^2+2)=0; find x", "0", ""),
    ("Model positive x; x^6=64; find x", "2", ""),
    ("Model positive x; (x-1)*(x^2-2)=0; find x", "", ""),
    ("Model positive x; (x+2)*(x^2+1)=0; find x", "", ""),
    ("Measure S:Segment; S.start.x=0 m; S.start.y=0 m; S.end.x=3 m; S.end.y=400 cm; find S.length in m", "5", "m"),
    ("Measure M:Motion; M.distance=1 ft; M.time=1 s; find M.speed in in per s", "12", "in per s"),
    ("Theory X:RightTriangle; X.a=3; X.b=4; find X.hypotenuse", "5", ""),
    ("A circle has 9 square meters. Find its radius in meters.", "", ""),
    ("Theory type Flow(x:real); f:Flow; f.x=7; find f.x", "7", ""),
    ("A box has a width of 3 m and depth of 2 kg. Find the volume.", "", ""),
    ("Measure A:Density; A=3 kg; A=4 L; find A.density", "3/4", "kg/dm^3"),
    ("Theory type Trap(x:real,y:real)=y=x^4; T:Trap; T.y=16; find T.x", "", ""),
    ("Measure X:Motion; X.distance=40 km; X.time=2 hours; find X.speed", "20", "km/h"),
    ("A square has a side of 2 cm and an area of 1 m^2. Find its side in cm.", "", ""),
];

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for &(problem, expected, unit) in CASES {
        let d = discover(problem, DEFAULT_BUDGET);
        match &d.certificate {
            Some(cert)
                if !expected.is_empty()
                    && cert.problem == problem
                    && json!(cert.answer)["value"] == expected
                    && d.unit.as_deref().unwrap_or_default() == unit
                    && cert.verify()
                    && lean::verify_goal(cert)? => {}
            None if expected.is_empty() => {}
            _ => return Err(format!("failed measurement control for {problem}")),
        }
        cases.push(json!({"problem":problem,"interpretation":d.interpretation,
            "clauses":d.clauses,"unit":d.unit,"certificate":d.certificate,"reason":d.reason,"work":d.work}));
    }
    Ok(json!({"cases":cases}))
}
