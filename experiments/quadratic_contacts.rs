//! Test enclosing radii against independent diameter and barycenter bounds.
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    super::certified_reductions::check(&[
        // A single enclosing interval, two endpoints and an interior site.
        ("Model real x,r; r>=3; (x-8)^2<=(r-3)^2; (x-7)^2<=r^2; minimum r",Some("3")),
        ("Model real x,r; r>=2; r>=1; (x+2)^2<=(r-2)^2; (x-4)^2<=(r-1)^2; minimum r",Some("9/2")),
        ("Model real t,a,b; t>=1; 2*t^2>=2*((a+3)^2+(2*b-4)^2); t^2>=(a-3)^2+(2*b+4)^2; t^2>=a^2+4*b^2; maximum 6-2*t",Some("-4")),
        // Equal-distance sites surround the origin. Their barycentric
        // weights are (3/8,5/16,5/16) and (1/4,1/4,1/4,1/4).
        ("Model real x,y; nonnegative t; (x-5)^2+y^2<=t^2; (x+3)^2+(y-4)^2<=t^2; (x+3)^2+(y+4)^2<=t^2; minimum t",Some("5")),
        ("Model real r,z,x,y; r>=2; (x-1)^2+(y-2)^2+(z-2)^2<=(r-2)^2; (x-1)^2+(y+2)^2+(z+2)^2<=(r-2)^2; (x+1)^2+(y-2)^2+(z+2)^2<=(r-2)^2; (x+1)^2+(y+2)^2+(z-2)^2<=(r-2)^2; minimum r",Some("5")),
        // Unbounded lower branch, excluded contact and irrational radius.
        ("Model real x,r; (x+1)^2<=r^2; (x-1)^2<=r^2; minimum r",None),
        ("Model real x,r; r>=0; (x+1)^2<r^2; (x-1)^2<=r^2; minimum r",None),
        ("Model real x,y,r; r>=0; x^2+y^2<=r^2; (x-1)^2+(y-1)^2<=r^2; minimum r",None),
    ])
}
