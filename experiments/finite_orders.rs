//! Can the constraints identify the objects being ordered, when every
//! scalar in the question represents a comparison or an adjacency?
use crate::{
    goal::{discover_with_resources, Answer, Resources},
    Result,
};
use serde_json::{json, Value};

fn question(n: usize, k: usize, cycle: bool) -> (String, usize) {
    let edges: Vec<_> = (0..n)
        .flat_map(|i| (0..n).map(move |j| (i, j)))
        .filter(|&(i, j)| if cycle { i != j } else { i < j })
        .collect();
    let mut name = vec![vec![String::new(); n]; n];
    let mut w = vec![vec![0; n]; n];
    let mut names = vec![];
    let mut target = vec![];
    for (a, &(i, j)) in edges.iter().enumerate() {
        name[i][j] = format!("e{}", (13 + edges.len()) * a + 5 * k);
        w[i][j] = 1 + (7 * i + 3 * j * j + 4 * i * j + k * (2 + i + 3 * j)) % 31;
        names.push(name[i][j].clone());
        target.push(format!("{}*{}", w[i][j], name[i][j]));
    }
    let mut rows = vec![];
    if cycle {
        let sum = |filter: &dyn Fn(usize, usize) -> bool| {
            edges
                .iter()
                .filter(|&&(i, j)| filter(i, j))
                .map(|&(i, j)| name[i][j].as_str())
                .collect::<Vec<_>>()
                .join("+")
        };
        for i in 0..n {
            rows.push(format!("{}=1", sum(&|a, _| a == i)));
            rows.push(format!("{}=1", sum(&|_, b| b == i)));
        }
        for s in 1..(1usize << n) - 1 {
            rows.push(format!(
                "{}>=1",
                sum(&|i, j| s >> i & 1 == 1 && s >> j & 1 == 0)
            ));
        }
    } else {
        for i in 0..n {
            for j in i + 1..n {
                for z in j + 1..n {
                    let v = format!("{}+{}-{}", name[i][j], name[j][z], name[i][z]);
                    rows.extend([format!("{v}>=0"), format!("{v}<=1")]);
                }
            }
        }
        rows.extend([format!("{}=1", name[0][2]), format!("{}=0", name[1][3])]);
    }
    let high = k % 2 == 1;
    if high {
        names.reverse();
    }
    let p = format!(
        "Space {} in 0..1; where {}; {} {}",
        names.join(","),
        rows.join(" & "),
        if high { "maximum" } else { "minimum" },
        target.join("+")
    );
    // Independent control on the original objects. Enumerate the
    // permutations directly and charge the original pair or step costs.
    let mut best = None;
    permutations(
        &mut (0..n).collect::<Vec<_>>(),
        usize::from(cycle),
        &mut |order| {
            let mut rank = vec![0; n];
            for (i, &v) in order.iter().enumerate() {
                rank[v] = i;
            }
            let cost: usize = if cycle {
                (0..n).map(|i| w[order[i]][order[(i + 1) % n]]).sum()
            } else {
                if rank[0] > rank[2] || rank[1] < rank[3] {
                    return;
                }
                edges
                    .iter()
                    .filter(|&&(a, b)| rank[a] < rank[b])
                    .map(|&(a, b)| w[a][b])
                    .sum()
            };
            best = Some(best.map_or(
                cost,
                |v: usize| if high { v.max(cost) } else { v.min(cost) },
            ));
        },
    );
    (p, best.unwrap())
}

pub(super) fn permutations(items: &mut [usize], first: usize, visit: &mut impl FnMut(&[usize])) {
    if first == items.len() {
        visit(items);
        return;
    }
    for i in first..items.len() {
        items.swap(first, i);
        permutations(items, first + 1, visit);
        items.swap(first, i);
    }
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 7..=8 {
        for k in 0..5 {
            for cycle in [true, false] {
                let (problem, expected) = question(n, k, cycle);
                let d = discover_with_resources(&problem, Resources::with_work(2_000_000));
                let c = d.certificate.ok_or("incomplete order")?;
                if !matches!(&c.answer,Answer::Value{value} if value==&expected.to_string())
                    || c.problem != problem
                    || !c.verify()
                {
                    return Err("unverified order".into());
                }
                let peak = d
                    .resources
                    .ok_or("missing storage report")?
                    .peak_table_bytes;
                let limits = Resources {
                    table_bytes: peak,
                    work: d.work,
                    workers: None,
                };
                for short in [
                    Resources {
                        table_bytes: peak - 1,
                        ..limits
                    },
                    Resources {
                        work: d.work - 1,
                        ..limits
                    },
                ] {
                    if discover_with_resources(&problem, short)
                        .certificate
                        .is_some()
                        || c.verify_with_resources(short).is_ok()
                    {
                        return Err("incomplete order certified".into());
                    }
                }
                cases.push(json!({"problem":problem,"expected":expected,"certificate":c,"work":d.work,"peak_table_bytes":peak}));
            }
        }
    }
    Ok(json!({"answered":cases.len(),"cases":cases}))
}
