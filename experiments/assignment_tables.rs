//! On small instances, independently enumerate assignments and schedules.
//! Transport has real variables, so use a matching price bound instead.
use crate::Result;
use serde_json::{json, Value};

fn tuple(xs: &[usize]) -> String {
    format!(
        "({})",
        xs.iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(",")
    )
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in 3..=6 {
        let a = (1..=n).map(|k| k * k).collect::<Vec<_>>();
        let b = (1..=n).rev().collect::<Vec<_>>();
        let mut best = 0;
        for mask in 0..1 << n {
            let (mut x, mut y) = (0, 0);
            for j in 0..n {
                if mask & (1 << j) == 0 {
                    x += a[j]
                } else {
                    y += b[j]
                }
            }
            best = best.max(x * y);
        }
        cases.push((format!("Assign each of {n} distinct goods to one of two agents. Their additive values in item order are {}, {}. Find the greatest product of their two total values.",tuple(&a),tuple(&b)),json!(best.to_string())));
        // The only cheap routes are from the first source to destinations
        // one and two, and from the second source to destination three.
        // They fill all demands with the cheapest unit price in each column.
        cases.push((format!("Two sources with supplies ({},2) must serve three destinations with demands (1,{n},2). The unit cost rows are (2,1,7), (6,4,3). Shipments are nonnegative real quantities. Find the least total cost.",n+1),json!((n+8).to_string())));
        let mut cycle = usize::MAX;
        let mut schedule = usize::MAX;
        let distance = |i: usize, j: usize| 2 + (i * i + 3 * i * j + 5 * j) % 13;
        super::finite_orders::permutations(&mut (0..n).collect::<Vec<_>>(), 0, &mut |order| {
            let cost = order
                .iter()
                .zip(order.iter().cycle().skip(1))
                .map(|(&i, &j)| distance(i, j))
                .sum();
            cycle = cycle.min(cost);
            if order.iter().find(|&&i| i == 0 || i == n - 1) == Some(&(n - 1)) {
                let mut time = 0;
                let cost = order
                    .iter()
                    .map(|&i| {
                        time += b[i];
                        time * a[i]
                    })
                    .sum();
                schedule = schedule.min(cost);
            }
        });
        cases.push((format!("Cities are numbered 0 through {}. The cost from r to a different s is 2 plus the least nonnegative residue of r²+3rs+5s modulo 13. Find the cheapest directed cycle visiting every city exactly once.",n-1),json!(cycle.to_string())));
        cases.push((format!("A single machine executes jobs 1 through {n} one at a time without interruption or idle time from time zero. Durations are {} and weights are {}. The first member must precede the second in each pair ({n},1). Minimize the sum of weight times completion time.",tuple(&b),tuple(&a)),json!(schedule.to_string())));
        let points = (0..n)
            .map(|i| format!("({i},{})", i % 2))
            .collect::<Vec<_>>()
            .join(", ");
        let service = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| a[j] * (i.abs_diff(j) + (i % 2).abs_diff(j % 2)))
                    .sum::<usize>()
            })
            .min()
            .unwrap();
        cases.push((format!("The sites {points} have respective loads {}. Place depots at exactly 1 sites. Assign each site to a single depot. Minimize total load times Manhattan distance.",tuple(&a)),json!(service.to_string())));
    }
    super::inferred_declarations::compare(cases)
}
