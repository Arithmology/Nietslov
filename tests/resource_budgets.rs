use nietslov::{
    api, execute,
    goal::{discover, discover_with_resources, Answer, Resources},
};
use serde_json::json;

#[test]
fn caller_controls_replay_and_unknown_is_distinct_from_invalid() {
    let spec = api::specification("construct").unwrap();
    let mut request = spec["resource_example"].clone();
    let d = execute(&request).unwrap();
    assert_eq!(d["work"], 22620);
    assert_eq!(d["answer"]["value"], "20735");
    let mut check = json!({"operation":"verify","certificate":d["certificate"],"budget":d["work"]});
    assert_eq!(execute(&check).unwrap()["valid"], true);
    check["budget"] = json!({"work":22619});
    assert_eq!(execute(&check).unwrap_err(), "budget exhausted");
    check["budget"] = request["budget"].clone();
    check["certificate"]["answer"]["value"] = json!("0");
    assert_eq!(execute(&check).unwrap()["valid"], false);
    request["strategy"] = json!("direct");
    assert_eq!(execute(&request).unwrap()["certificate"], d["certificate"]);
    request["budget"] = d["work"].clone();
    let legacy = execute(&request).unwrap();
    assert_eq!(legacy["certificate"], d["certificate"]);
    assert!(legacy.get("resources").is_none());
    for bad in [
        json!({"workers":0}),
        json!({"work":-1}),
        json!({"table_bytes":1.5}),
        json!({"workk":1}),
    ] {
        request["budget"] = bad;
        assert!(execute(&request).is_err());
    }
    let mut other = api::specification("verify").unwrap()["example"].clone();
    other["budget"] = json!(100);
    assert!(execute(&other).is_err());
}

#[test]
fn retained_storage_is_shared_within_each_box_and_reusable_across_boxes() {
    let spec = api::specification("construct").unwrap();
    for name in [
        "resource_example",
        "factored_example",
        "partial_sums_example",
        "balanced_draws_example",
        "extended_budget_example",
    ] {
        let q = spec[name]["problem"].as_str().unwrap();
        let mut limits = Resources::with_work(25000);
        let full = discover_with_resources(q, limits);
        let bytes = full.resources.unwrap().peak_table_bytes;
        assert!(bytes > 0);
        let c = full.certificate.unwrap();
        limits.table_bytes = bytes;
        assert!(c.verify_with_resources(limits).unwrap());
        assert_eq!(
            discover_with_resources(q, limits)
                .certificate
                .unwrap()
                .answer,
            c.answer
        );
        limits.table_bytes -= 1;
        let short = discover_with_resources(q, limits);
        assert!(short.certificate.is_none(), "{name}");
        assert_eq!(
            short.reason.as_deref(),
            Some("table budget exhausted"),
            "{name}"
        );
        let usage = short.resources.unwrap();
        assert!(usage.peak_table_bytes <= limits.table_bytes);
        assert_eq!(usage.required_table_bytes, Some(bytes));
        assert_eq!(
            c.verify_with_resources(limits).unwrap_err(),
            "table budget exhausted",
            "{name}"
        );
    }
}

#[test]
fn decoding_keeps_the_first_colliding_prefix_and_unequal_lower_bounds() {
    let q = "Model natural a,b,c,d; a>1; b>0; c>0; a^3+b^3+c^3=d^3; minimum d";
    let c = discover(q, 16384).certificate.unwrap();
    assert!(c.verify());
    let Answer::Extremum { example, value, .. } = c.answer else {
        panic!()
    };
    assert_eq!(value, "6");
    assert_eq!(
        [&example["a"], &example["b"], &example["c"]].map(String::as_str),
        ["4", "5", "3"]
    );
}

#[test]
fn oversized_products_have_exact_costs_without_visiting_tuples() {
    let names = (0..100)
        .map(|i| format!("x{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let q = format!("Space {names} in 0..1; maximum (100+x0)^32");
    let d = discover_with_resources(&q, Resources::with_work(usize::MAX));
    assert_eq!(d.work, 0);
    assert_eq!(d.reason.as_deref(), Some("finite product exceeds budget"));
    assert_eq!(
        d.resources.unwrap().required_work.unwrap(),
        (1u128 << 100).to_string()
    );
}

#[test]
fn partition_generation_and_lean_export_accept_native_limits() {
    let q = api::specification("partition_proof").unwrap()["example"]["problem"].clone();
    let mut proof = json!({"operation":"partition_proof","problem":q,"scope":"count","budget":{"table_bytes":0}});
    assert_eq!(execute(&proof).unwrap_err(), "table budget exhausted");
    proof["budget"] = json!({"workers":1});
    assert_eq!(execute(&proof).unwrap()["count"], "8");
    let c = discover(q.as_str().unwrap(), 16384).certificate.unwrap();
    let mut lean = json!({"operation":"lean_source","certificate":c,"budget":{"work":0}});
    assert_eq!(execute(&lean).unwrap_err(), "budget exhausted");
    lean["budget"] = json!({"workers":2});
    assert!(execute(&lean)
        .unwrap()
        .as_str()
        .unwrap()
        .contains("certified"));
}

#[test]
fn workers_share_one_counter_even_at_the_last_unit() {
    let q = api::specification("construct").unwrap()["balanced_draws_example"]["problem"]
        .as_str()
        .unwrap();
    let d = discover(q, 16384);
    for workers in [1, 2, 32] {
        let mut limits = Resources {
            workers: std::num::NonZeroUsize::new(workers),
            ..Resources::with_work(d.work)
        };
        let exact = discover_with_resources(q, limits);
        assert_eq!(exact.work, d.work);
        assert!(exact.resources.unwrap().workers_used <= workers);
        assert_eq!(
            exact.certificate.unwrap().answer,
            d.certificate.as_ref().unwrap().answer
        );
        limits.work -= 1;
        let short = discover_with_resources(q, limits);
        assert!(short.certificate.is_none());
        assert_eq!(short.work, limits.work);
    }
}
