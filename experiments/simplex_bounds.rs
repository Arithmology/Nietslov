//! Can a candidate on a one-dimensional face certify the global bound?
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    super::certified_reductions::check(&[
        (
            "Model nonnegative x,y,z; x+y+z=1; maximum 4*x*y+2*x*z",
            Some("1"),
        ),
        (
            "Model nonnegative a,b,c; 2*a+3*b+5*c=6; minimum 7-6*a*b-5*a*c",
            Some("-2"),
        ),
        (
            "Model nonnegative x,y,z; x+y+z=1; maximum 4*x*y+x+3",
            Some("73/16"),
        ),
        (
            "Model nonnegative a,b,c,d,e; a+b+c+d+e=2; minimum 1-3*(a*b+b*c+c*d+d*e+e*a)",
            Some("-2"),
        ),
        (
            "Model nonnegative a,b,c,d; 12=2*a+3*b+4*c+d; maximum a*b+c*d",
            Some("9"),
        ),
        (
            "Model nonnegative a,b,c,d; a+b+c+d=1; maximum 4*a*b+4*c*d-6*a*c",
            Some("1"),
        ),
        (
            "Model nonnegative a,b,c,d,e,f; 3*a+b+c+d+e+f=5; maximum 3*a*b+b*c+c*d+d*e+e*f+3*f*a",
            Some("25/4"),
        ),
        // Better interior point, excluded maximizer, missing sign and integer restriction.
        (
            "Model nonnegative x,y,z; x+y+z=1; maximum x*y+y*z+z*x",
            None,
        ),
        (
            "Model nonnegative x,y,z; x+y+z=1; x<=1/3; maximum 4*x*y+2*x*z",
            None,
        ),
        (
            "Model real x,y,z; x+y+z=1; x>=0; y>=0; maximum 4*x*y+2*x*z",
            None,
        ),
        ("Model natural x,y,z; x+y+z=1; maximum 4*x*y+2*x*z", None),
    ])
}
