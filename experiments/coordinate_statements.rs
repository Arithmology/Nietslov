//! Reflections, translated circles and both signs of an oriented radius.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for h in 1..=7 {
        let w = 2 * h;
        let r = h * h;
        let distance = r + 1;
        // The perpendicular bisector fixes the first coordinate at h.
        // The remaining coordinate is 2 in the first case and ±1 in the second.
        cases.push((format!("A point Q=(a,b) on the line a+b={} is equidistant from (0,0) and ({w},0). Find a^2+b^2.",h+2),json!((r+4).to_string())));
        cases.push((format!("A real point (u,v) has squared distances {distance},{distance} respectively from (0,0), ({w},0). Find every possible value of u+v."),json!([(h-1).to_string(),(h+1).to_string()])));
        // Three noncollinear axis intercepts have center zero.
        cases.push((format!("A circle passes through ({h},0), (0,{h}) and (-{h},0). What is its squared radius?"),json!(r.to_string())));
        cases.push((format!("An oriented circle has center (a,b) and signed radius t. The distances from its center to ({h},0), (0,{h}), (-{h},0) equal |t|, |t|, |t| respectively. Determine all possible values of t."),json!([(-h).to_string(),h.to_string()])));
        // The objective at the center is -h and its gradient has norm 5.
        cases.push((format!("A point R lies on the circle centered at ({h},-{h}) of radius {h}. What is the maximum of 3R.x+4R.y?"),json!((4*h).to_string())));
    }
    super::inferred_declarations::compare(cases)
}
