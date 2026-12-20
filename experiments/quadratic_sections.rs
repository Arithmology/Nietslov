//! Do bounds on the free coordinates give attainable extrema in the original model?
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    // The product bound is tight on a diagonal. On the plane y+z=-x,
    // y²+z² is at least x²/2 with equality when y=z.
    ("Model real x,y; x^2+y^2=1; minimum x*y",Some("-1/2")),
    ("Model real x,y,z; x+y+z=0; x^2+y^2+z^2=1; maximum x^2",Some("2/3")),
    // Compare coefficients in independent square coordinates.
    ("Model real t,u,v; u+v=0; 2*u+2*v=0; 3=2*t^2+u^2+v^2; minimum 4*t^2+u^2+v^2",Some("3")),
    ("Model real p,q,r; (p+q)^2+(q-r)^2+3*r^2=5; maximum 2*(p+q)^2+2*(q-r)^2-3*r^2",Some("10")),
    ("Model real x,y; x^2+2*y^2=1; maximum 6*y^2",Some("3")),
    // Equal coordinates attain the square of the sum divided by dimension.
    ("Model real a,b,c,d,e,f,g,h,j; a+b+c+d+e+f+g+h+j=3; minimum a^2+b^2+c^2+d^2+e^2+f^2+g^2+h^2+j^2",Some("1")),
    // The product of two nonnegative summands is largest at equal mass.
    ("Model real x,y; 3*x^2+2*y^2=1; maximum (4*x*y)^2",Some("2/3")),
    ("Model real a,b,c; a+b=0; a^2+b^2+c^2=2; maximum (3*b*c)^2",Some("9/2")),
    // A negative extreme supplies the largest magnitude.
    ("Model real x,y,z; x^2+y^2+z^2=1; maximum (x^2-3*y^2+2*z^2)^2",Some("9")),
    // Irrational value, unbounded objectives and inconsistent premises.
    ("Model real x,y; x^2+y^2=1; minimum x^2+x*y",None),
    ("Model real x,y; x^2-y^2=1; maximum x^2",None),
    ("Model real x,y; x^2-y^2=1; maximum (2*x*y)^2",None),
    ("Model real x,y; x+y=0; x-y=0; x^2+y^2=1; minimum x^2",None),
];

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    let mut answered = 0;
    for &(problem, expected) in CASES {
        let d = discover(problem, DEFAULT_BUDGET);
        if let Some(c) = &d.certificate {
            let (Answer::NormalizedExtremum { value, .. } | Answer::Extremum { value, .. }) =
                &c.answer
            else {
                return Err("unexpected answer type".into());
            };
            if Some(value.as_str()) != expected || c.problem != problem || !c.verify() {
                return Err(format!("invalid optimum for {problem}"));
            }
            answered += 1;
        } else if expected.is_some() {
            return Err(format!("missing optimum for {problem}"));
        }
        cases.push(json!({"problem":problem,"expected":expected,"certificate":d.certificate,"reason":d.reason,"work":d.work}));
    }
    Ok(json!({"answered":answered,"cases":cases}))
}
