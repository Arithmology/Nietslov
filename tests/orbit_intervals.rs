use nietslov::{api, execute};
use serde_json::{json, Value};

fn request() -> Value {
    api::specification("construct").unwrap()["orbit_interval_example"].clone()
}

#[test]
fn label_order_and_ties_agree_with_full_product() {
    let mut q = request();
    let original = q["problem"].as_str().unwrap().to_owned();
    for axes in ["h,j,k,l", "k,l,j,h", "l,k,j,h", "j,h,l,k"] {
        q["problem"] = json!(original.replacen("h,j,k,l", axes, 1));
        q["budget"]["work"] = json!(10000);
        let full = execute(&q).unwrap();
        assert_eq!(full["work"], 10000);
        q["budget"]["work"] = json!(4096);
        let fast = execute(&q).unwrap();
        assert_eq!(fast["answer"], full["answer"]);
        assert!(fast["certificate"].is_object());
        assert_eq!(fast["answer"]["count"], "441");
    }
}

#[test]
fn require_complete_action_and_sign_equivalence() {
    let mut q = request();
    let original = q["problem"].as_str().unwrap().to_owned();
    for bad in [
        original.replace("g>0", "g>A"),
        original.replace("+49 &", "+50 &"),
        original.replacen("*10+", "*9+", 1),
        format!("{}; count", original.rsplit_once(" & ").unwrap().0),
        original.replace("1..10", "[1,2,3,4,5,6,7,8,10,10]"),
        original.replace("max(h,j,k,l)", "max(h,j,k,k)"),
    ] {
        assert_ne!(bad, original);
        q["problem"] = json!(bad);
        let result = execute(&q).unwrap();
        assert!(
            result["answer"].is_null() && result["certificate"].is_null(),
            "{bad}"
        );
    }
}

#[test]
fn incomplete_search_and_forged_counts_do_not_verify() {
    let mut q = request();
    let r = execute(&q).unwrap();
    let mut proof =
        json!({"operation":"verify","certificate":r["certificate"],"budget":q["budget"]});
    assert_eq!(execute(&proof).unwrap()["valid"], true);
    let work = r["work"].as_u64().unwrap();
    let bytes = r["resources"]["peak_table_bytes"].as_u64().unwrap();
    for (field, limit) in [("work", work - 1), ("table_bytes", bytes - 1)] {
        q["budget"] = request()["budget"].clone();
        q["budget"][field] = json!(limit);
        let stopped = execute(&q).unwrap();
        assert!(stopped["answer"].is_null() && stopped["certificate"].is_null());
        proof["budget"] = q["budget"].clone();
        assert!(execute(&proof).is_err());
    }
    proof["budget"] = request()["budget"].clone();
    proof["certificate"]["answer"]["count"] = json!("442");
    assert_eq!(execute(&proof).unwrap()["valid"], false);
}
