//! Can one mathematical relation recover different requested quantities?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    ("Model positive speed,elapsed; rate(18,4,speed); rate(27,elapsed,speed); find elapsed",Some("6")),
    ("Model positive distance1,mass; rate(distance1,12,5); rate(mass,3,distance1); find mass",Some("180")),
    ("Model positive u,v; ratio(u,v,1,2); u+v=12; find u*v",Some("32")),
    ("Model natural m,n; m+3*n=24; m=2*n-1; find n",Some("5")),
    ("Model real a,b; a*b=12; a+b=7; a>b; find a^2+b^2",Some("25")),
    ("Model real x; positive y; x=3; find x",Some("3")),
    ("Model natural x; 2*x=3; find x",None),
    ("Model real r; rate(0,0,r); find r",None),
    ("Model poly f 2; f(0)=4; f(2)=7; f(-2)=9; find f(3)",Some("23/2")),
    ("Model poly u 2; u[1]=3; u(0)=7; find u(4)-u(-4)",Some("24")),
    ("Model poly h <=3; h(-2)=3; h(2)=11; find h(-2)+h(2)",Some("14")),
    ("Model poly f 1; poly g 1; f(0)=2; f(3)=8; g(0)=-1; g(1)=3; find f(g(2))",Some("16")),
    ("Model poly p 3; p[3]=2; p[1]=-1; find p(2)-p(-2)",Some("28")),
    ("Model poly g <=2; g(-1)=7; g(0)=2; g(1)=7; find g[2]",Some("5")),
    ("Model poly f 2; f(-1)=0; f(0)=1; f(1)=2; find f(3)",None),
    ("Model poly f <=3; f(1)=0; find f(2)",None),
    ("Model seq natural a 8=2,4|a(i-1)+a(i-2); find total(a)",Some("174")),
    ("Model seq real b 6 = 1 | b(i-1)/2; find avg(b)",Some("21/64")),
    ("Model seq integer y 7 = 0 | y(i-1)+i^2; find y(7)",Some("139")),
    ("Model seq natural s 4=4,3,7,9; seq natural t 4=2|s(i)*t(i-1); find t(4)",Some("378")),
    ("Model seq integer z 11=1,-2|z(i-1)-z(i-2); find z(11)",Some("2")),
    ("Model seq natural a 6=5|a(i-1)+2; positive x; rate(total(a),x,3); find x",Some("20")),
    ("Model seq natural a 3=1|a(i-1)/2; find total(a)",None),
    ("Model seq real a 3=1|a(i)+1; find a(3)",None),
    ("Model real d; point P=2,0; point R=5,4; distance(P,R,d); find d",Some("5")),
    ("Model point A=4,3; point B; point C=1,0; turn(B,C,A); find B.x",Some("4")),
    ("Model point P=2,5; point R=7,9; point M; midpoint(P,R,M); find M.x+M.y",Some("23/2")),
    ("Model real h; point P=2,0; point R=4,6; point S=1,h; collinear(P,R,S); find h",Some("-3")),
    ("Model point A=0,0; point B=1,2; point C=2,2; real u; point D=u,4; perpendicular(A,B,C,D); find u",Some("-2")),
    ("Model point P=2,5; point Q; point R; reflectY(P,1,Q); translate(Q,2,7,R); find R.x*R.y",Some("16")),
    ("Model point A=0,0; point B=0,0; point C=4,5; parallel(A,B,A,C); find C.x",None),
    ("Model point A=0,0; point B=1,1; real d; distance(A,B,d); find d",None),
    ("Model rel observation(a,b,c)=a*b=c&a>0; real x; observation(x,x,25); find x",Some("5")),
    ("Model rel shear(A,k,B)=B.x=A.x+k*A.y&B.y=A.y; point U=3,7; point V=17,7; real k; shear(U,k,V); find k",Some("2")),
    ("Model rel link(a,b,t)=a+2*b=t; positive x,y; link(x,y,13); link(y,x,14); find x-y",Some("1")),
    ("Model rel sample(x,y)=y=(x-2)^2; positive a; sample(a,25); find a",Some("7")),
    ("Model rel combine(a,b,c)=a^2+b^2=c; seq natural u 4=1|u(i-1)+1; positive x; combine(x,u(4),41); find x",Some("5")),
    ("Model rel pair(a,b,k)=a+b=k; poly p 1; pair(p(0),p(4),18); find p(2)",Some("9")),
    ("Model rel square(x,y)=y=x*x; real x; square(x,25); find x",None),
    ("Model rel link(a,b)=a*b=0&a!=0; real x; link(0,x); find x",None),
];

fn test(q: &str, expected: Option<&str>, prove: bool) -> Result<Value> {
    let d = discover(q, DEFAULT_BUDGET);
    let mut value = None;
    if let Some(c) = &d.certificate {
        if c.problem != q || !c.verify() || (prove && !lean::verify_goal(c)?) {
            return Err(format!("invalid model proof for {q}"));
        }
        value = match &c.answer {
            Answer::Value { value } | Answer::Determined { value, .. } => Some(value.as_str()),
            _ => return Err(format!("unexpected answer kind for {q}")),
        };
    }
    if value != expected {
        return Err(format!("independent control failed for {q}"));
    }
    Ok(
        json!({"problem":q, "certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}),
    )
}

pub fn study() -> Result<Value> {
    let cases = CASES
        .iter()
        .map(|(q, v)| test(q, *v, true))
        .collect::<Result<Vec<_>>>()?;
    let mut generated = 0;
    for r in 1..=6 {
        for t in 1..=6 {
            let a = r * t;
            // Keep the oracle outside every request. Vary direction, names
            // and clause order. The plain equation is a separate control.
            for (q, v) in [
                (format!("Model real x; rate(x,{t},{r}); find x"), a),
                (format!("Model positive x; rate({a},x,{r}); find x"), t),
                (format!("Model real x; rate({a},{t},x); find x"), r),
                (
                    format!("Model real x,y; rate({a},{t},x); y=x+1; find y"),
                    r + 1,
                ),
                (
                    format!("Model real b,c; c=b+1; rate({a},{t},b); find c"),
                    r + 1,
                ),
                (format!("Determine z given {a}={t}*z"), r),
            ] {
                test(&q, Some(&v.to_string()), false)?;
                generated += 1;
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
