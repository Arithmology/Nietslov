//! Enumerate independent symbol assignments and test neighbors directly.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for (height, width) in [(2, 3), (3, 2), (3, 3)] {
        for k in [2usize, 3] {
            for strict in [false, true] {
                let mut count = 0;
                let cells = height * width;
                for mut code in 0..k.pow(cells as u32) {
                    let mut marks = [0; 9];
                    for x in &mut marks[..cells] {
                        *x = code % k;
                        code /= k;
                    }
                    if (0..cells).all(|p| {
                        (p % width == 0 || marks[p - 1] <= marks[p])
                            && (p < width || marks[p - width] >= marks[p] + usize::from(strict))
                    }) {
                        count += 1;
                    }
                }
                let down = if strict { "strictly" } else { "weakly" };
                cases.push((format!("How many {height} by {width} arrays of symbols 1 through {k} have weakly increasing rows and {down} decreasing columns?"),json!(count.to_string())));
            }
        }
    }
    super::inferred_declarations::compare(cases)
}
