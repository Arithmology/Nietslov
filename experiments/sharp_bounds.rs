//! Do exact certificates still hold after changing the support, the basis,
//! the optimization direction, or a condition needed for attainment?
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    super::certified_reductions::check(&[
        ("Model real p,q,r,s; 2*p^2+2*q^2+2*r^2+2*s^2=44; 3*p+3*q+3*r+3*s=24; maximum ((2*q-2*s)*(r-p)*(s-p)*(r-s)*(q-r)*(p-q))^2",Some("1728")),
        ("Model real u,v,w,t; u+v+w+t=4; u^2+v^2+w^2+t^2=7; maximum (u-v)^2*(u-w)^2*(u-t)^2*(v-w)^2*(v-t)^2*(w-t)^2",Some("27/4")),
        ("Model real u,v,w; u^2+v^2+w^2=2; minimum 5*(u^2+v^2+w^2)^2+2*(u^2-v^2)^2+3*(v*w+u*w)^2",Some("20")),
        ("Model real x,y; x^2+y^2=8; maximum 12*x^2*y^2",Some("192")),
        ("Model real p,r,q,s; p*r+q*s=0; p^2+q^2=1; s^2+r^2=1; minimum -2*p+5*q-4*r+2*s",Some("-9")),
        ("Model real x,y,z,w; 3*x^2+3*y^2=12; z^2+w^2=4; 2*x*z+2*y*w=0; maximum 3*x+y+z+5*w+1",Some("17")),
        ("Model real x,y,z,t; t>=5+x+y+z; t>=5+x-y-z; t>=5-x+y-z; t>=5-x-y+z; t>=x+3*y-z; t>=x-3*y-z; t>=-x+y+2*z; t>=-x-3*y-z; t>=4-2*x-y-z; t>=1+x+2*y-z; t>=2-x+3*y+z; t>=2*x+y-z; minimum t",Some("5")),
        ("Model real u,v,w,t; u+v+w+t=4; u^2+v^2+w^2+t^2=1; maximum ((u-v)*(u-w)*(u-t)*(v-w)*(v-t)*(w-t))^2",None),
        ("Model real x,y,z,w; x^2+y^2=1; z^2+w^2=1; x*z+y*w=0; x<1; maximum 3*x+y+z+5*w",None),
        ("Model real a,b; a^2+b^2=2; a>b; a>0; b>0; maximum a^2*b^2",None),
        ("Model real x,t; t>x; t>-x; minimum t",None),
        ("Model real a,b,c,d; a+b+c+d=0; a^2+b^2+c^2+d^2=6; minimum 11-2*((a-b)*(a-c)*(a-d)*(b-c)*(b-d)*(c-d))^2",Some("-853")),
    ])
}
