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
    ("A rectangle has a width of 80 cm and an area of 4 m^2. What is its height in metres?", "5", "metres"),
    ("A square has an area of 900 cm². Find its side in m.", "3/10", "m"),
    ("A right triangle has leg a of 3 m and leg b of 400 cm. Find the hypotenuse in m.", "5", "m"),
    ("A motion has 15 km and 30 min. What is its speed in km/h?", "30", "km/h"),
    ("A cube has volume 8 L. Calculate its side in cm.", "20", "cm"),
    ("A box has width 20 cm, height 40 cm and depth 0.1 m. Find the volume in litres.", "8", "litres"),
    ("A triangle has a base of 10 and a height of 3. What is its area?", "15", ""),
    ("A flow has 15 litres and 30 seconds. What is its rate in mL/s?", "500", "mL/s"),
    ("A trapezoid has base 4, top 8 and height 3. Find the area.", "18", ""),
    ("A sphere has a radius of 3. Calculate its volume over pi.", "36", ""),
    ("A prism has a base area of 4 square metres and a height of 25 cm. Find its volume in cubic metres.", "1", "cubic metres"),
    ("A rectangle has a width of 5 ft and a height of 18 in. What is its area in square feet?", "15/2", "square feet"),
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
    ("A square has 4 m. What is its area in m^2?", "", ""),
    ("A rectangle has width 3 cm and height 5 kg. Find the area in cm^2.", "", ""),
    ("A square has side 3 cm. Find its area.", "9", "cm^2"),
    ("A square has side 3 cm. Find its area in cm.", "", ""),
    ("A rectangle has a width of 5 but no height. Find the area.", "", ""),
    ("Measure A:Motion; B:Box; A.time=B.width; A=2 km; A=60 s; find A in m/s", "", ""),
    ("Measure A:Motion; A.distance=30; A.time=3 s; find A.speed in m/s", "", ""),
    ("Measure A:Motion; A=1 km; A=1 mi; A=1 h; find A in m/s", "", ""),
    ("Measure B:Box; B.width=5 cm; B.height=4 cm; find B in cm^3", "", ""),
    ("Theory T:Transfer; T.source=1; T.amount=2; T.target=3; find T.result", "", ""),
    ("Theory P:Proportion; P.a=2; P.b=0; P.c=3; P.d=0; find P.a", "", ""),
    ("Theory D:Division; D.divisor=3; D.remainder=3; D.quotient=6; find D.dividend", "", ""),
    ("What is the area of a rectangle with length 7 cm and width 4 cm?", "28", "cm^2"),
    ("A rectangle is 6 m wide and 9 m long. Calculate the perimeter.", "30", "m"),
    ("A journey has distance 35 km and duration 0.5 h. What is its average speed?", "70", "km/h"),
    ("Find the volume in litres of a cube with a side length of 25 cm.", "125/8", "litres"),
    ("A square has an area of 1 m^2. Find its perimeter in mm.", "4000", "mm"),
    ("A square has area 4 m^2 and perimeter 8 m. Find its side.", "2", "m"),
    ("A circle has 3 m^2. Find its radius in m.", "", ""),
    ("A rectangle is 80 cm wide and 1 m long. Find its area.", "", ""),
    ("A cube has volume 2 L. Find its side in cm.", "", ""),
    ("A flow has 12 mL and 3. What is its rate?", "", ""),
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
    ("A right triangle has a = 3 and b = 4. Find its hypotenuse.", "5", ""),
    ("A circle has 9 square meters. Find its radius in meters.", "", ""),
    ("Theory type Flow(x:real); f:Flow; f.x=7; find f.x", "7", ""),
    ("A box has a width of 3 m and depth of 2 kg. Find the volume.", "", ""),
    ("Measure A:Density; A=3 kg; A=4 L; find A.density", "3/4", "kg/dm^3"),
    ("Theory type Trap(x:real,y:real)=y=x^4; T:Trap; T.y=16; find T.x", "", ""),
    ("A trip has a distance of 40 km and duration 2 hours. Find its speed.", "20", "km/h"),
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
