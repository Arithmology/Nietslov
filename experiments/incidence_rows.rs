//! Compare ordered incidence constraints with direct permutations,
//! exhaustive scores and a first-column recurrence.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    // In a two-row rectangle the leftmost cells use a single vertical
    // tile or two horizontal tiles. The empty board has one tiling.
    let (mut a, mut b) = (1, 1);
    for width in 2..=5 {
        (a, b) = (b, a + b);
        cases.push((format!("How many domino tilings cover a fixed 2 by {width} grid of unit cells using horizontal or vertical dominoes, without overlap or gaps?"),json!(b.to_string())));
    }
    for n in [3usize, 5] {
        let pairs = (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| [i, j]))
            .collect::<Vec<_>>();
        let count = (0..1usize << pairs.len())
            .filter(|mask| {
                let mut wins = vec![0; n];
                for (k, edge) in pairs.iter().enumerate() {
                    wins[edge[(mask >> k) & 1]] += 1;
                }
                wins.iter().all(|&w| w == n / 2)
            })
            .count();
        cases.push((format!("{n} named teams play once per pair with no draws. How many assignments of wins give every team exactly {} {}?",n/2, if n==3 {"win"}else{"wins"}),json!(count.to_string())));
    }
    let mut counts = [0usize; 2];
    super::finite_orders::permutations(&mut (1..=9).collect::<Vec<_>>(), 0, &mut |p| {
        let valid = |i: usize, step: usize| p[i] + p[i + step] + p[i + 2 * step] == 15;
        if (0..3).all(|i| valid(i * 3, 1) && valid(i, 3)) {
            counts[0] += 1;
            counts[1] += usize::from(valid(0, 4) && valid(2, 2));
        }
    });
    for (lines, count) in ["rows and columns", "rows, columns and both main diagonals"]
        .into_iter()
        .zip(counts)
    {
        cases.push((format!("How many 3 by 3 arrays use each of the integers 1 through 9 once, with all {lines} having one common sum? Count rotations and reflections as distinct arrays."),json!(count.to_string())));
    }
    let count = (0..3usize.pow(9))
        .filter(|&k| {
            let x = |i: u32| ((k / 3usize.pow(i)) % 3) as i32 - 1;
            let valid = |i, step| {
                matches!(x(i), 0 | 1)
                    && matches!(x(i) + x(i + step), 0 | 1)
                    && x(i) + x(i + step) + x(i + 2 * step) == 1
            };
            (0..3).all(|i| valid(3 * i, 1) && valid(i, 3))
        })
        .count();
    cases.push(("How many 3 by 3 matrices with entries -1, 0, 1 have every row sum and column sum equal to 1 and every initial partial sum in each row (from the left) and column (from the top) in {0,1}? Count labeled arrays.".into(),json!(count.to_string())));
    let best = (0..512usize)
        .filter(|m| {
            let row = |i: usize| (m >> (3 * i)) & 7;
            (0..3).all(|i| (0..i).all(|j| (row(i) & row(j)).count_ones() <= 1))
        })
        .map(usize::count_ones)
        .max()
        .unwrap();
    cases.push(("What is the maximum number of ones in a 3 by 3 binary matrix if no two rows have ones in the same two columns?".into(),json!(best.to_string())));
    super::inferred_declarations::compare(cases)
}
