//! Enumerate the objects directly, independently of the indicator tables.
use crate::Result;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for n in [2usize, 3] {
        let count = (0..1usize << (n * n))
            .filter(|&mask| {
                let edge = |i: usize, j: usize| mask >> (i * n + j) & 1 == 1;
                (0..n).all(|i| {
                    !edge(i, i)
                        && (0..n).all(|j| !edge(i, j) || (0..n).all(|k| !edge(j, k) || edge(i, k)))
                })
            })
            .count();
        cases.push((
            format!("Count strict partial orders on a labeled {n}-element set."),
            json!(count.to_string()),
        ));

        let count = (0..n.pow((n * n) as u32))
            .filter(|&index| {
                let f = |i: usize, j: usize| index / n.pow((i * n + j) as u32) % n;
                (0..n).all(|a| (0..n).all(|b| (0..n).all(|c| f(f(a, b), c) == f(a, f(b, c)))))
            })
            .count();
        let labels = if n == 2 { "9,-2" } else { "-5,0,4" };
        cases.push((
            format!("How many associative binary operations on {{{labels}}}?"),
            json!(count.to_string()),
        ));

        let size = 1usize << n;
        let count = (0..1usize << size)
            .filter(|&mask| {
                // Compare all comparable pairs, including nonadjacent pairs.
                let bit = |i: usize| (mask >> i) & 1;
                (0..size).all(|i| (0..size).all(|j| (i & j) != i || bit(i) <= bit(j)))
            })
            .count();
        cases.push((format!("How many maps from the {n}-dimensional Boolean cube to {{0,1}} are nondecreasing in every coordinate?"),json!(count.to_string())));

        let mut words = (0..size).collect::<Vec<_>>();
        words.swap(0, 1);
        let mut lists = 0usize;
        super::finite_orders::permutations(&mut words, 1, &mut |w| {
            if (0..size).all(|i| (w[i] ^ w[(i + 1) % size]).count_ones() == 1) {
                lists += 1;
            }
        });
        cases.push((format!("List all {n}-bit words once starting at {:0n$b}. Consecutive words must differ in one bit, including the last and first. How many such lists are there? Reversing the traversal gives a different list.",1),json!(lists.to_string())));

        let count = (0..32usize)
            .filter(|&start| {
                let mut state = start;
                for _ in 0..n {
                    let left = ((state << 1) | (state >> 4)) & 31;
                    state ^= left;
                }
                state == start
            })
            .count();
        cases.push((format!("A ring of 5 labeled binary sites updates synchronously. For left, center and right values p,q,r the next center value is p+q-2pq. How many starting patterns return after {n} steps, including shorter periods?"),json!(count.to_string())));
    }
    super::inferred_declarations::compare(cases)
}
