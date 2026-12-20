//! Use the known polynomial x² + n x + b as a control, never as input.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for h in 1..=4 {
        for n in 1..=3 {
            let b = 2 - n;
            let x = h + n;
            let value = x * x + n * x + b;
            let c = h * (h + n);
            let d = 2 * h;
            cases.push((format!("A rational polynomial g satisfies g(t+{h})-g(t)={d}t+{c} and g(0)={b}. Find g({x})."),json!(value.to_string())));
            cases.push((format!("An unknown rational polynomial p satisfies p(x+{h})-2p(x)+p(x-{h})={} and p(0)={b} and p(1)={}. Determine p({x}).",2*h*h,b+n+1),json!(value.to_string())));
            cases.push((format!("A polynomial f over the rationals satisfies f'(x)+f(x+{h})-f(x)={}x+{} and f(0)={b}. Find f'({x}).",2+d,c+n),json!((2*x+n).to_string())));
            // The constant is free, but cancels in the requested value.
            cases.push((
                format!(
                    "A rational polynomial f satisfies f(t+{h})-f(t)={d}t+{c}. Find f({x})-f(0)."
                ),
                json!((value - b).to_string()),
            ));
        }
    }
    super::inferred_declarations::compare(cases)
}
