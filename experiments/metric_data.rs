//! Check scaled figures with known measurements. No coordinates of
//! derived points or solved equations are supplied to the engine.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 1i64..=7 {
        let v = |x: i64| json!(x.to_string());
        // Scale a 3-4-5 triangle. AM-GM on the three face areas gives
        // equality at the cube for the box family.
        cases.push((
            format!(
                "A right triangle has area {} and hypotenuse {}. Find its perimeter.",
                6 * k * k,
                5 * k
            ),
            v(12 * k),
        ));
        cases.push((format!("A rectangular box has positive real side lengths a,b,c. The sides satisfy ab+bc+ca={}. Find the maximum squared volume.",3*k),v(k.pow(3))));
        // Symmetry fixes the second center coordinate. The two opposite
        // disk endpoints give a diameter lower bound, attained halfway.
        cases.push((format!("A circle has center (r,y), radius r>0 and passes through (2,-{k}) and (2,{k}). Find all radii."),json!([Ratio::new(k*k+4,4).to_string()])));
        cases.push((format!("Closed disks in two dimensions have data (x,y,radius) (-{k},1,2), ({k},1,2). What is the smallest radius of a disk containing both?"),v(k+2)));
        // A rectangle's diagonals bisect each other. In a right triangle
        // the altitude intersection is the right vertex and the equidistant
        // point is the midpoint of the opposite edge.
        let width = 2 * k;
        cases.push((format!("Let A=(0,0), B=({width},0), C=(0,4), D=({width},4). Let P be the intersection of lines AD and BC. Find the squared area of triangle ABP."),v(width*width)));
        cases.push((format!("Triangle ABC has vertices A=(0,0), B=({width},0), C=(0,6). Let H be the intersection of the perpendicular from B to AC and the perpendicular from C to AB. Let O be equidistant from A,B,C. What is the squared distance between O and H?"),v(9+k*k)));
    }
    super::inferred_declarations::compare(cases)
}
