use nietslov::{
    api, execute,
    goal::{discover, Answer, Certificate, Resources, DEFAULT_BUDGET},
};
use serde_json::json;

fn prove(p: &str, value: &str) -> Certificate {
    let d = discover(p, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    assert!(matches!(&c.answer, Answer::GramExtremum{value:v,..} if v==value));
    assert_eq!(c.problem, p);
    assert!(c
        .verify_with_resources(Resources::with_work(d.work))
        .unwrap());
    assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
    c
}

#[test]
fn respect_original_coordinates_and_guards() {
    let q = &api::specification("construct").unwrap()["distance_example"];
    let p = q["problem"].as_str().unwrap();
    let c = prove(p, "2");
    assert_eq!(json!(c), execute(q).unwrap()["certificate"]);
    assert!(c.lean_source().is_err());
    prove(
        &p.replace("(x0-x1)^2+(y0-y1)^2>=b", "b<=(y1-y0)^2+(x0-x1)^2"),
        "2",
    );
    prove("Model real p,q,r,s,t,u,v; p^2+q^2=2; r^2+s^2=2; u^2+v^2=2; (p-r)^2+(q-s)^2>=t; (u-p)^2+(v-q)^2>=t; (u-r)^2+(v-s)^2>=t; maximum t","6");
    for problem in [
        p.replace("(x0-x1)^2+(y0-y1)^2", "(x0-y1)^2+(y0-x1)^2"),
        p.replace("(x0-x1)^2", "(y0-y1)^2"),
        p.replace("(x0-x1)^2+(y0-y1)^2", "(x0-x2)^2+(y0-y2)^2"),
        p.replacen(">=b", ">b", 1),
        p.replacen("=1", "=2", 1),
        p.replace("b>0", "b<=1"),
        p.replace("b>0", "x0>0"),
        p.replace("maximum", "minimum"),
        p.replace("real", "integer"),
    ] {
        let mut bad = c.clone();
        bad.problem = problem.clone();
        assert!(!bad.verify(), "{problem}");
        assert!(
            discover(&problem, DEFAULT_BUDGET).certificate.is_none(),
            "{problem}"
        );
    }
}

#[test]
fn sign_witness_replays_without_search() {
    // Scale and permute the terms independently of their declarations.
    let mut p = "Model nonnegative t; real ".to_string();
    let names = (0..12)
        .flat_map(|j| ["x", "y", "z"].map(|a| format!("{a}{j}")))
        .collect::<Vec<_>>();
    p += &names.join(",");
    for j in 0..12 {
        p += &format!("; 7=z{j}^2+x{j}^2+y{j}^2");
        for i in 0..j {
            p += &format!("; t<=(y{i}-y{j})^2+(x{j}-x{i})^2+(z{i}-z{j})^2");
        }
    }
    p += "; maximum t";
    let c = prove(&p, "14-14/sqrt(5)");
    let limits = Resources::with_work(1200);
    assert!(discover(&p, limits.work).certificate.is_none());
    assert!(c.verify_with_resources(limits).unwrap());
    for edit in 0..5 {
        let mut bad = c.clone();
        let Answer::GramExtremum { value, gram } = &mut bad.answer else {
            unreachable!()
        };
        match edit {
            0 => *value = "14".into(),
            1 => gram[0][1] = "0".into(),
            2 => gram[0].clear(),
            3 => gram[6][6] = "-1".into(),
            _ => {
                for (i, j) in [(1, 2), (2, 1)] {
                    for a in [i, i + 6] {
                        for b in [j, j + 6] {
                            let old = &gram[a][b];
                            gram[a][b] = old
                                .strip_prefix('-')
                                .map_or_else(|| format!("-{old}"), str::to_owned);
                        }
                    }
                }
            }
        }
        assert!(!bad.verify());
    }
}
