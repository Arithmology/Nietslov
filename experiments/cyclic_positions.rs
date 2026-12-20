//! Enumerate paths, marked polygons and bracelet orbits independently.
use crate::Result;
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for k in 2i64..=7 {
        let v = |x: i64| json!(x.to_string());
        let n = k + 5;
        let mut sum = 0;
        for i in 1..n {
            for j in i + 1..n {
                // Three distinct shorter arcs iff the three angular
                // gaps on a circle are distinct.
                let a = i;
                let b = j - i;
                let c = n - j;
                if a != b && b != c && a != c {
                    sum += i + j;
                }
            }
        }
        cases.push((format!("On a regular {n}-gon numbered 0 through {}, choose two other vertices r<s in addition to vertex 0. Require that the three pairwise shorter arc lengths in edge units for the three vertices are all distinct. What is the sum of r+s over all such pairs? Keep labeled configurations distinct.",n-1),v(sum)));

        let mut sum = 0;
        for mask in 0..256 {
            let mut height = 0;
            let mut up = Vec::new();
            for i in 1..=8 {
                if mask & (1 << (i - 1)) != 0 {
                    height += 1;
                    up.push(i);
                } else {
                    height -= 1;
                }
                if height < 0 {
                    break;
                }
            }
            if height == 0 && up.iter().sum::<i64>() % k == 0 && up[2] - up[0] >= 2 {
                sum += up[1] * up[3];
            }
        }
        cases.push((format!("Consider paths of 8 steps, each +1 or -1, starting and ending at height zero and never going below zero. Number steps from 1. Write p<q<r<s for the up-step positions. Keep paths with p+q+r+s congruent to 0 modulo {k} and r-p>=2. Determine the sum of qs over the remaining paths."),v(sum)));

        let mut paths = vec![vec![0i64]];
        for _ in 1..6 {
            let mut next = Vec::new();
            for p in paths {
                for h in 0..=p[p.len() - 1] + 1 {
                    let mut q = p.clone();
                    q.push(h);
                    next.push(q);
                }
            }
            paths = next;
        }
        let sum = paths
            .iter()
            .filter(|p| p[5] > 0)
            .map(|p| p.iter().sum::<i64>())
            .filter(|s| s % k == 0)
            .map(|s| s * s)
            .sum();
        cases.push((format!("Length-six Catalan area sequences start with zero. Each entry at position k (numbered from 1) lies in 0 through k-1 and is an integer. Each later entry is at most one more than the previous entry. Among sequences whose sum is a multiple of {k} and whose last entry is positive, find the sum, over all such sequences, of the square of the sum of their entries."),v(sum)));

        let n = k + 2;
        let mut seen = BTreeSet::new();
        let mut count = 0;
        for mask in 0..1 << n {
            let mut word = (0..n).map(|j| (mask >> j) & 1).collect::<Vec<i64>>();
            if word.iter().sum::<i64>() != 2 || seen.contains(&word) {
                continue;
            }
            let changes = word
                .iter()
                .zip(word.iter().cycle().skip(1))
                .filter(|(a, b)| a != b)
                .count();
            if changes > k as usize {
                continue;
            }
            count += 1;
            for _ in 0..2 {
                for _ in 0..n {
                    seen.insert(word.clone());
                    word.rotate_left(1);
                }
                word.reverse();
            }
        }
        cases.push((format!("{n} beads carry labels 0,1 summing to 2. The sum of squared label differences over the {n} adjacent pairs, including the wraparound pair, is at most {k}. Identify configurations under all rotations and reflections. How many different bracelets remain?"),json!(count.to_string())));

        let mut sum = 0;
        for mut code in 0..81 {
            let a: [i64; 4] = std::array::from_fn(|_| {
                let x = code % 3;
                code /= 3;
                x
            });
            if a.iter().sum::<i64>() != 3 || a.iter().map(|x| x * x).sum::<i64>() != 5 {
                continue;
            }
            let [p, q, r, s] = a;
            let u = p * q + q * r + r * s + s * p;
            let z = (p - q).pow(2) + (q - r).pow(2) + (r - s).pow(2) + (s - p).pow(2);
            if u > 0 && z <= 10 {
                sum += (u + k) * (p + r);
            }
        }
        cases.push((format!("For each labeled cyclic sequence (p,q,r,s) with entries in {{0,1,2}}, put U equal to the sum of xy over consecutive ordered pairs, including (s,p), and Z equal to the sum of squared consecutive differences. Keep sequences with sum 3, sum of squares 5, U>0 and Z<=10. Find the sum of (U+{k})(p+r) over these sequences."),v(sum)));
    }
    super::inferred_declarations::compare(cases)
}
