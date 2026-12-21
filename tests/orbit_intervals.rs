use nietslov::execute;
#[path = "../experiments/bracelet.rs"]
mod bracelet;
use serde_json::{json, Value};

fn request() -> Value {
    json!({"operation":"construct","problem":bracelet::question(10,7,1),"budget":{"work":4096,"table_bytes":1024}})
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
        original.replacen("h)*10+", "h)*9+", 1),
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

#[test]
fn same_order_and_guard_under_exact_rewrites() {
    let q = bracelet::alternate(12, 4, 2);
    let expected = bracelet::control(12, 4, 2).0.to_string();
    let plain = bracelet::question(12, 4, 2);
    for case in [
        q.clone(),
        q.replace(">=ord", "<=ord").replace("g>0", "1<=g"),
        q.replace("max(h,j,k,l)=12", "max(l,h,j,k)>11"),
        q.replace("1..12", "[2,1,3,4,5,6,7,8,9,10,12,11]"),
        q.replace("h+j>2", "4*h+4*j>8 & 2<h+j"),
        q.replace("*2198", "*(13^3+1)"),
        q.replace(
            "det([[2*B,B+C-4],[B+C-4,2*C]])",
            "det([[2*B,B+C-4,0],[B+C-4,2*C,0],[B,C,1]])",
        ),
        plain.replace("0*12+", ""),
        plain.replacen("0*12+", "0*9+", 1),
        plain.replace("*12+", "*15+"),
        plain.replace("g>0", "g>=1"),
        plain.replace("8*(A+B)>(A-B)^2+16", "h+j>2 & j+2>h & h+2>j"),
    ] {
        let c = nietslov::goal::discover(&case, 4096)
            .certificate
            .unwrap_or_else(|| panic!("{case}"));
        assert!(matches!(&c.answer, nietslov::goal::Answer::Count{count} if count == &expected));
        assert!(c.verify());
    }
}

#[test]
fn never_infer_equivalence_from_a_partial_match() {
    let q = bracelet::alternate(12, 4, 2);
    let r = nietslov::goal::discover(&q, 4096);
    let mut proof = r.certificate.unwrap();
    for bad in [
        q.replacen("3+2*(", "4+2*(", 1),
        q.replacen("*2198", "*2197", 1),
        q.replace("*2198", "*1900"),
        q.replacen(">=ord", "<=ord", 1),
        q.replace("h+2>j", "h+2>=j"),
        q.replace("h+2>j", "2>h+j"),
        q.replace("h+j>2 & ", ""),
        q.replace("B+C-4", "B+C-3"),
        q.replace("g>0", "g>0 & h>j"),
        q.replace("max(h,j,k,l)=12", "max(h,j,k,l)>=11"),
    ] {
        assert_ne!(bad, q);
        proof.problem = bad.clone();
        assert!(
            !proof
                .verify_with_resources(nietslov::goal::Resources::with_work(512))
                .unwrap_or(false),
            "{bad}"
        );
        assert!(
            nietslov::goal::discover(&bad, 512).certificate.is_none(),
            "{bad}"
        );
    }
}

#[test]
fn wide_partial_bound_skips_unrepresentable_expansion() {
    let names = (0..17)
        .map(|i| format!("x{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let problem = format!(
        "Space {names} in 1..13; where max({names})=13 & (x13+x14+x15+x16)^6+1<=x12; count"
    );
    let result = nietslov::goal::discover(&problem, 4096);
    assert!(result.certificate.is_none());
    assert!(result.partial.is_some());
}
