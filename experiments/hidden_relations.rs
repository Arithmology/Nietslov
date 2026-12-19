//! Recover an observation from hidden relations and test the hypotheses
//! that make each cancellation, split or choice of scale exhaustive.
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    super::certified_reductions::check(&[
        ("Model real r,t; r!=t; r^3-3*r=t^3-3*t; r^3+r^2-4*r=t^3+t^2-4*t; find (r^4-t^4)^2",Some("225")),
        ("Model real r,t; r^3-3*r=t^3-3*t; r^3+r^2-4*r=t^3+t^2-4*t; find (r^4-t^4)^2",None),
        ("Model positive w,z; real s,t; s!=t; w+z=7; w*s+z*t=13; w*s^2+z*t^2=47; w*s^3+z*t^3=133; find w*s^8+z*t^8",Some("32807")),
        ("Model real s,t; positive w,z; s!=t; w+z=7; w*s+z*t=13; w*s^2+z*t^2=47; w*s^3+z*t^3=133; find w*s^8+z*t^8",Some("32807")),
        ("Model positive a,b,c,d; a*b=c; a*d=c^2; find d-b*c",Some("0")),
        ("Model real a,b,c,d; a*b=c; a*d=c^2; find d-b*c",None),
        ("Model real a,b,c; a!=0; a^3+b^2+c=12; a^3-b^2-c=4; a*b=4; find a+b+c",Some("4")),
        ("Model real a,b,c; a!=0; a^3+b^2+c=-4; a^3-b^2-c=-12; a*b=4; find a+b+c",Some("-4")),
        ("Image y given x^2+y^2+z^2=101; x*y+y*z=54; x*z=8",Some("-9,-6,6,9")),
        ("Image u^2+w^2 given u*w=8; v*w+u*v=54; u^2+v^2+w^2=101",Some("20,65")),
        ("Image z^2 given x^2+y^2+z^2=1; x*y+y*z=2; x*z=3",None),
        ("Image x^2+y^2 given x^2+y^2+z^2=101; x*y+y*z=54",None),
    ])
}
