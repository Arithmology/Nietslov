//! Submit intact, misapplied, unfinished and null evidence to every check.
use crate::{execute, Result};
use serde_json::{json, Value};

/// Find evidence for the first input, then attach it to both.
fn replays(
    [search, check]: [&'static str; 2],
    [path, field]: [&'static str; 2],
    inputs: [Value; 2],
) -> Result<(&'static str, &'static str, [Value; 2])> {
    let mut request = inputs[0].clone();
    request["operation"] = json!(search);
    let found = execute(&request)?;
    let evidence = found.pointer(path).ok_or("missing evidence")?;
    let attach = |mut input: Value| {
        input[field] = evidence.clone();
        input
    };
    Ok((check, field, inputs.map(attach)))
}

pub fn study() -> Result<Value> {
    // A limit certificate encloses its problem, so move the target there.
    let limit = execute(&json!({
        "operation":"certify","seeds":[0],"updates":[["1/3",0],["1/3","2/3"]],"target":"1/4"
    }))?;
    let mut moved = limit.clone();
    moved["problem"]["target"] = json!("1/2");
    let square = |n: u32| {
        json!({"manifest":{
            "version":1,"unknowns":{"x":"0..9"},
            "constraints":[format!("x^2={n}")],"goal":{"find":"x"}
        }})
    };
    let checks = [
        (
            "verify",
            "certificate",
            [limit, moved].map(|c| json!({"certificate":c})),
        ),
        replays(
            ["manifest", "verify"],
            ["/certificate", "certificate"],
            [square(9), square(16)],
        )?,
        replays(
            ["exclusion"; 2],
            ["", "proof"],
            [
                json!({"seeds":[0],"updates":[[3,0],[3,1]]}),
                json!({"seeds":[0],"updates":[[3,0],[3,1],[0,2]]}),
            ],
        )?,
        replays(
            ["induce"; 2],
            ["/frontier/0", "model"],
            [
                json!({"readings":["A","B","A","C"]}),
                json!({"readings":["A","A","B","C"]}),
            ],
        )?,
        replays(
            ["transfer"; 2],
            ["/links/0", "link"],
            [
                json!({"systems":[[[0],[0],[1]],[[0,0],[0,0],[0,1]]]}),
                json!({"systems":[[[0],[2],[1]],[[0,0],[0,0],[0,1]]]}),
            ],
        )?,
        replays(
            ["blindspots"; 2],
            ["/audits/0", "audit"],
            [
                json!({"systems":[[[1],[0]],[[1],[2],[3],[0]]]}),
                json!({"systems":[[[0],[0]],[[1],[2],[3],[0]]]}),
            ],
        )?,
        replays(
            ["necessity"; 2],
            ["/proof", "proof"],
            [
                json!({"system":[[1],[2],[3],[0]]}),
                json!({"system":[[1],[0]]}),
            ],
        )?,
    ];
    let mut cases = vec![];
    for (operation, field, [intact, misapplied]) in checks {
        // A search without a result returns null, so a caller may submit it.
        let mut arguments = intact.clone();
        arguments[field] = Value::Null;
        let mut request = arguments.clone();
        request["operation"] = json!(operation);
        let Err(error) = execute(&request) else {
            return Err(format!("{operation} accepted null evidence"));
        };
        cases.push(json!({
            "operation":operation,"evidence":"null","arguments":arguments,
            "error":error,"expected_exit":1
        }));
        let mut trials = vec![
            ("intact", intact.clone(), json!(true)),
            ("misapplied", misapplied, json!(false)),
        ];
        // Only these two report an exhausted budget as an open verdict.
        if ["blindspots", "necessity"].contains(&operation) {
            let mut short = intact;
            short["budget"] = json!(1);
            trials.push(("unfinished", short, Value::Null));
        }
        for (evidence, arguments, expected) in trials {
            let mut request = arguments.clone();
            request["operation"] = json!(operation);
            let valid = execute(&request)?["valid"].clone();
            if valid != expected {
                return Err(format!(
                    "{operation} returned {valid} for {evidence} evidence"
                ));
            }
            cases.push(json!({
                "operation":operation,"evidence":evidence,"arguments":arguments,
                "valid":valid,"expected_exit":u8::from(evidence != "intact")
            }));
        }
    }
    Ok(json!({"cases":cases}))
}
