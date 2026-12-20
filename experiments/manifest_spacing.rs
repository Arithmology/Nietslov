//! Compare wrapped source text with an independently submitted single line.
use crate::{manifest::Manifest, Result};
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in 2..=4 {
        let originals = [
            format!("For permutations X,Y of {n} letters. How many ordered pairs satisfy XY⁻¹=identity?"),
            format!("For a real coefficient polynomial Q(t)=b₀+b₁t+⋯+b₃t³ with sum of squared coefficients {n}, maximize the square of the coefficient of t³ in the Laurent product Q(t)Q(1/t).")
        ];
        for statement in originals {
            let one = Manifest::Statement {
                version: 1,
                statement: statement.clone(),
            };
            let compiled = one.compile()?;
            if compiled == statement {
                return Err("unrecognized control".into());
            }
            for gap in ["  ", "\n  ", " \n    "] {
                let wrapped = statement.replace(' ', gap);
                let yaml = format!("version: 1\nstatement: |-\n  {wrapped}");
                let source = Manifest::parse(&yaml)?;
                if source.compile()? != compiled {
                    return Err("line breaks changed the compiled problem".into());
                }
                cases.push(json!({"yaml":yaml, "control":statement, "compiled":compiled}));
            }
        }
    }
    Ok(json!({"cases":cases}))
}
