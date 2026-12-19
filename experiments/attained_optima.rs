//! Can the solver prove a bound and construct a point attaining it?
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    super::certified_reductions::check(&[
    ("Model nonnegative u,v,w,r; real z; u+v+w+r=1; z<=4*u-3*v+1*w-1*r; z<=4*v-3*w+1*r-1*u; z<=4*w-3*r+1*u-1*v; z<=4*r-3*u+1*v-1*w; maximum z",Some("1/4")),
    ("Model real x,y; x+2*y=7; minimum (x-1)^2+3*(y-1)^2",Some("48/7")),
    ("Model positive a,b,c; 2*a*b+5*b*c+4*c*a=30; minimum 7-2*(a*b*c)^2",Some("-43")),
    ("Model real s,t; t=s^3+2*s; (t-4)*(t+1)*t=0; t!=0; minimum 2*t+3",Some("1")),
    ("Model real u,v,w; u+v+w=15; u^2+v^2+w^2=77; find u*v+v*w+w*u",Some("74")),
    ("Model real u,v,w,z,r; u^2=2; u*v=3; v^2+w^2=11; w*z=5; z^2+r^2=19; find (u*w*r)^2",Some("197")),
    ("Space draw a,b,c,d,e,f,g from 1..7; where a<b & b<c & c<d & d<e & e<f & f<g; expectation max(a,g)-min(b,c)",Some("5")),
    ("Space pick a,b,c,d,e from 1..17; where mod(a+b+c+d+e,17)=3; count",Some("364")),
    ("Model real a,b,c,d; a+b=5; 2*a-b=1; c+d=9; c-d=1; find (a*d-b*c)^2",Some("49")),
    ("Model real x,y; x+y=2; x>1; minimum x",None),
    ("Model real a,b; maximum a^2-b^2",None),
    ("Model real a,b,c; 2*a*b+5*b*c+4*c*a=30; maximum (a*b*c)^2",None),
    ("Model real s,t; t=s^3+2*s; t*(t-4)=0; t!=0; t!=4; maximum t",None),
    ("Model real u,v,w; u+v+w=15; u^2+v^2+w^2=5; find u*v+v*w+w*u",None),
    ("Model real u,v,w,z,r; u^2=2; u*v=3; v^2+w^2=11; w*z=5; z^2+r^2=1; find (u*w*r)^2",None),
    ("Space draw a,b,c from 1..4; where a<b; expectation max(a,b)/(a-4)",None),
    ("Model nonnegative u,v,w,r,s; real z; u+v+w+r+s=1; z<=2*u+3*v+w+5*r+4*s; z<=2*v+3*w+r+5*s+4*u; z<=2*w+3*r+s+5*u+4*v; z<=2*r+3*s+u+5*v+4*w; z<=2*s+3*u+v+5*w+4*r; maximum z",None),
    ])
}
