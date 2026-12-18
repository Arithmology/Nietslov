//! Does merging equal residual observations preserve probability mass?
use super::sample;
use crate::{
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean, Rational, Result,
};
use serde_json::{json, Value};

const CASES:&[(&str,Option<&str>)]=&[
    ("Space x,y in 1..6; probability x+y=7",Some("1/6")),
    ("Space x,y in 1..6; where x+y>=6; probability x=y",Some("2/13")),
    ("Space draw x,y from [1,1,1,2,2]; probability x=y",Some("2/5")),
    ("Space pick x,y from 1..5; expectation x+y",Some("6")),
    ("Space draw x,y from 1..4; count",Some("12")),
    ("Space s in -2..2; sum s^2",Some("10")),
    ("Space x in 1..3; R:Rectangle; R.width=x; R.height=x+1; expectation R.area",Some("20/3")),
    ("Space x,y in 0..4; where x+y=4; maximum x*y",Some("4")),
    ("Space x in 1..4; where x<0; count",Some("0")),
    ("Space x in 1..4; where x<0; expectation x",None),
    ("Space x in 1..4; where x=1; find x",Some("1")),
    ("Space x in 1..4; find x",None),
    ("Space x in [2,3,3,7]; minimum x",Some("2")),
    ("Space x in 1..3; y in 1..4; where x<=y & y<3; probability x<y",Some("1/3")),
    ("Space x,y in 1..6; let s=x+y; maximum s",Some("12")),
    ("Space b,a in 1..3; probability b<=a",Some("2/3")),
    ("Space x in 1..3; R:Rectangle; R.width=x; R.height=x+1; where R.area<=8; probability R.width=2",Some("1/2")),
    ("Space pick x,y from [5,1,1]; probability x<y",Some("0")),
    ("Space draw x,y from [5,1,1]; probability x<y",Some("1/3")),
    ("Space draw a,b from 1..3; draw x,y from 1..3; probability x=a",Some("1/3")),
    ("Space draw x,y from [7]; count",Some("0")),
    ("Space a,b in [1,2,2]; where a!=b; probability a>b",Some("1/2")),
    ("Space x in -2..2; where x!=0; probability x<0",Some("1/2")),
    ("Space x,y in 1..4; probability (x+y=5 | x=y) & x<=3",Some("3/8")),
    ("Space x in 0..5; where x=1 | x>=4; expectation x",Some("10/3")),
    ("Space x,y in 1..4; where x>1 & (x=y | y>2); count",Some("7")),
    ("Space a,b in -1..1; probability a<b | b<a",Some("2/3")),
    ("Space a,b in -1..1; where a=b; find a-b",Some("0")),
    ("Space a in 1..4; where a>4; sum a",Some("0")),
    ("Space a in 1..4; where a>4; maximum a",None),
    ("Space a in 1..4; where a>4; probability a>0",None),
    ("Space x in [2]; probability (x=1)*2",None),
    ("Space x in [1]; probability 2*(x=2)",None),
    ("Space x in [0]; let y=y; where y=1; find y",None),
    ("Space z in 1..4; R:Rectangle; R.width=z; expectation R.area",None),
    ("Space u in 1..3; draw a,b from [2,3,5]; expectation u*(a+b)",Some("40/3")),
    ("Space x in -2..2; y in 1..3; minimum x^2-y",Some("-3")),
    ("Space x,y in 1..3; probability x=y | x+y=4",Some("5/9")),
    ("Space draw m,n from 1..3; pick p,q from 3..5; count",Some("18")),
    ("Space x in [2,2,2,3]; probability x=2",Some("3/4")),
];

fn test(q: &str, expected: Option<&str>, prove: bool) -> Result<Value> {
    let d = discover(q, DEFAULT_BUDGET);
    let mut value = None;
    if let Some(c) = &d.certificate {
        if c.problem != q || !c.verify() || (prove && !lean::verify_goal(c)?) {
            return Err(format!("invalid proof for {q}"));
        }
        value = match &c.answer {
            Answer::Value { value } | Answer::Count { count: value } => Some(value.as_str()),
            _ => return Err(format!("unexpected answer kind for {q}")),
        };
    }
    if value != expected {
        return Err(format!("independent control failed for {q}"));
    }
    Ok(
        json!({"problem":q,"certificate":d.certificate,"work":d.work,"trials":d.trials,"reason":d.reason}),
    )
}

fn fraction(hits: usize, total: usize) -> String {
    Rational::new(hits.into(), total.into()).to_string()
}

// Independent control. Visit each ordered tuple once.
fn enumerate(mut positions: usize, target: usize) -> usize {
    let mut hits = 0;
    while positions > 0 {
        positions -= 1;
        let mut v = positions;
        let mut sum = 0;
        for _ in 0..8 {
            sum += v % 6 + 1;
            v /= 6
        }
        hits += usize::from(sum == target);
    }
    hits
}

pub fn study() -> Result<Value> {
    let cases = CASES
        .iter()
        .map(|(q, v)| test(q, *v, true))
        .collect::<Result<Vec<_>>>()?;
    let mut generated = 0;
    for n in 2usize..=7 {
        let xs = (0..n).map(|k| k % 3).collect::<Vec<_>>();
        for threshold in 0..=5 {
            for (head, sep) in [("", "in"), ("draw ", "from"), ("pick ", "from")] {
                let (mut count, mut hits, mut total) = (0, 0, 0);
                for (i, x) in xs.iter().enumerate() {
                    for (j, y) in xs.iter().enumerate() {
                        if (head == "draw " && i == j) || (head == "pick " && i >= j) {
                            continue;
                        }
                        count += 1;
                        hits += usize::from(x + y >= threshold);
                        total += x * y;
                    }
                }
                let prefix = format!("Space {head}x,y {sep} {xs:?}; ");
                for (q, v) in [
                    (
                        format!("probability x+y>={threshold}"),
                        fraction(hits, count),
                    ),
                    ("expectation x*y".into(), fraction(total, count)),
                ] {
                    test(&format!("{prefix}{q}"), Some(&v), false)?;
                    generated += 1;
                }
            }
        }
    }

    let q = "Space a,b,c,d,e,f,g,h in 1..6; probability a+b+c+d+e+f+g+h=28";
    let size = 6usize.pow(8);
    let hits = enumerate(size, 28);
    let result = test(q, Some(&fraction(hits, size)), false)?;
    let discovery = sample(5, || Ok(discover(q, DEFAULT_BUDGET)))?;
    let direct = sample(1, || {
        Ok(enumerate(
            std::hint::black_box(size),
            std::hint::black_box(28),
        ))
    })?;
    Ok(
        json!({"cases":cases,"generated":generated,"large":{"size":size,"hits":hits,"result":result,"discovery":discovery,"direct":direct,"verification":"native and explicit enumeration only"}}),
    )
}
