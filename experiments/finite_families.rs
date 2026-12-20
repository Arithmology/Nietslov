//! Count labeled structures directly and compare to their declarations.
use crate::{Rational, Result};
use serde_json::{json, Value};

fn ratio(a: usize, b: usize) -> Value {
    json!(Rational::new(a.into(), b.into()).to_string())
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for n in [2usize, 3] {
        let size = n * n;
        let mut best = 0;
        for mask in 0..1usize << size {
            let xs: Vec<_> = (0..size).filter(|i| mask >> i & 1 == 1).collect();
            let ok = xs.iter().all(|&a| {
                xs.iter().all(|&b| {
                    xs.iter().all(|&c| {
                        a >= b || b >= c || (a + b + c) % n != 0 || (a / n + b / n + c / n) % n != 0
                    })
                })
            });
            if ok {
                best = best.max(xs.len());
            }
        }
        cases.push((format!("What is the largest subset of the {size} two-tuples over the field of {n} elements containing no three distinct tuples with coordinatewise sum zero?"),json!(best.to_string())));

        // A commutator is the identity iff the two permutations commute.
        let mut ps = Vec::new();
        super::finite_orders::permutations(&mut (0..n).collect::<Vec<_>>(), 0, &mut |p| {
            ps.push(p.to_vec())
        });
        let mut count = 0;
        for p in &ps {
            for q in &ps {
                if (0..n).all(|i| p[q[i]] == q[p[i]]) {
                    count += 1;
                }
            }
        }
        cases.push((format!("For permutations P,Q of {n} letters write [R,S]=RSR⁻¹S⁻¹. How many ordered pairs satisfy [P,Q]=identity?"),json!(count.to_string())));
    }
    for n in [4usize, 5] {
        let mut edges = Vec::new();
        for j in 1..n {
            for i in 0..j {
                edges.push((i, j));
            }
        }
        let mut trees = 0;
        let mut paths = 0;
        for mask in 0..1usize << edges.len() {
            let mut reach = 1usize;
            let mut odd = 0;
            let mut degree = 0;
            for step in 0..n {
                for (e, &(i, j)) in edges.iter().enumerate() {
                    if mask >> e & 1 == 0 {
                        continue;
                    }
                    let pair = (1 << i) | (1 << j);
                    if reach & pair != 0 {
                        reach |= pair;
                    }
                    if step == 0 {
                        odd += (j - i) % 2;
                        degree += usize::from(i == 0);
                    }
                }
            }
            paths += usize::from(reach >> (n - 1) != 0);
            trees += usize::from(
                mask.count_ones() as usize == n - 1
                    && reach == (1 << n) - 1
                    && odd == 2
                    && degree == 1,
            );
        }
        cases.push((format!("Label the vertices of a complete graph 1 through {n}. An edge is blue when its endpoints differ by an odd number. Count its spanning trees with exactly two blue edges and degree one at vertex 1."),json!(trees.to_string())));
        let gaps = (1..n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        cases.push((format!("On vertices 1 through {n} join i<j when j-i is in {{{gaps}}}. Independently keep each edge with probability one half. Find the probability that 1 and {n} remain connected."),ratio(paths,1<<edges.len())));
    }

    // Enumerate physical tokens and compare positions, without computing
    // pair counts from label frequencies.
    for draws in [5, 6] {
        let (mut all, mut good) = (0, 0);
        for mut k in 0..6usize.pow(draws) {
            let mut row = vec![];
            let mut pairs = 0;
            for _ in 0..draws {
                let x = [1, 2, 2, 3, 3, 3][k % 6];
                k /= 6;
                pairs += row.iter().filter(|&&y| x == y).count();
                row.push(x);
            }
            if (1..=3).all(|x| row.contains(&x)) {
                all += 1;
                good += usize::from(pairs >= 3);
            }
        }
        cases.push((format!("A bag contains k tokens marked k for k=1,…,3. Draw {draws} times uniformly with replacement. Given all three labels appeared, what is the probability that at least 3 unordered pairs of draw positions have equal labels?"),ratio(good,all)));
    }
    // Two labels also permit a longer independent check. Select the
    // positions of the first label and weight the rest by their copies.
    let mut total = 0;
    let mut selected = 0;
    for mask in 1..(1usize << 17) - 1 {
        let a = mask.count_ones() as usize;
        let b = 17 - a;
        total += 1usize << b;
        if a * (a - 1) / 2 + b * (b - 1) / 2 >= 75 {
            selected += 1usize << b;
        }
    }
    cases.push(("A bag contains i tokens marked i for i=1,…,2. Draw 17 times uniformly with replacement. Given both labels appeared, what is the probability that at least 75 unordered pairs of draw positions have equal labels?".into(),ratio(selected,total)));
    // A straight tromino fills one whole row. Its complement cannot be
    // the bent tromino, even after a reflection.
    cases.push(("Use one copy of each of the two free trominoes to cover a fixed 2 by 3 rectangle. Rotations and flips of pieces are allowed. How many tilings are there when the board is labeled?".into(),json!("0")));
    super::inferred_declarations::compare(cases)
}
