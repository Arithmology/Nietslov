//! Use direct enumeration and Pascal's recurrence as independent controls.
use crate::{Rational, Result};
use num_integer::Integer;
use serde_json::{json, Value};

fn ratio(a: i64, b: i64) -> Value {
    json!(Rational::new(a.into(), b.into()).to_string())
}

pub fn study() -> Result<Value> {
    let mut cases = Vec::new();
    for t in 1i64..=6 {
        let n = t + 3;
        let mut hits = 0;
        let mut total = 0;
        for mask in 0..n.pow(4) {
            let mut a = [0; 4];
            let mut k = mask;
            for x in &mut a {
                *x = k % n + 1;
                k /= n;
            }
            a.sort();
            if a[3] - a[0] == 2 && a.iter().product::<i64>() % 2 == 0 {
                total += 1;
                hits += i64::from(a[0] + a[3] == a[1] + a[2]);
            }
        }
        cases.push((format!("Four fair {n}-sided dice show p,q,r,s. Their product is divisible by 2 and the largest minus the smallest is 2. What is the conditional probability that some partition into two pairs has equal pair sums?"),ratio(hits,total)));

        // Evaluate each subset and its two deletions directly.
        let quota = t + 3;
        let passes = |mask: usize| {
            let sum = (0..4)
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| i + 1)
                .sum::<i64>();
            sum >= quota && mask & 3 != 0 && mask & 12 != 0
        };
        let passed = (0..16).filter(|k| passes(*k)).collect::<Vec<_>>();
        let count = passed
            .iter()
            .filter(|&&k| !passes(k & !2) && !passes(k & !8))
            .count();
        cases.push((format!("Four voters have weights 1,2,3,4. A coalition passes if its weight is at least {quota}, it contains at least one of the first two voters and at least one of the last two. All coalitions are equally likely. Given that a coalition passes, what is the probability that voters 2 and 4 are both individually critical, meaning removing either one alone makes the coalition fail?"),ratio(count as i64,passed.len() as i64)));

        let mut posterior = [0, 0];
        for gain in 1..=2 {
            for u in 1..=n {
                for v in 1..=n {
                    if u != v && gain * u + v >= 5 {
                        posterior[gain as usize - 1] += if gain == 1 { 1 } else { 3 };
                    }
                }
            }
        }
        cases.push((format!("A hidden gain G equals 1 with probability 1/4 and 2 with probability 3/4. Independently sample u,v in order without replacement from 1 through {n} uniformly. The sensor reports R=Gu+v. Given R at least 5, what is the posterior probability that G=2?"),ratio(posterior[1],posterior.iter().sum())));

        let mut row = vec![0i64; n as usize + 1];
        row[0] = 1;
        for r in 1..row.len() {
            for j in (1..=r).rev() {
                row[j] += row[j - 1];
            }
        }
        let mut sum = 0;
        for i in 1..row.len() {
            for j in i + 1..row.len() {
                if i.gcd(&j) == 1 {
                    sum += row[i].gcd(&row[j]);
                }
            }
        }
        cases.push((format!("For every pair of indices 1<=u<v<={n} with gcd(u,v)=1, take the greatest common divisor of the two binomial coefficients C({n},u) and C({n},v). What is the sum of those greatest common divisors?"),json!(sum.to_string())));

        let mut sum = 0;
        let mut total = 0;
        for mask in 0..256 {
            let v: [i64; 8] = std::array::from_fn(|i| if mask & (1 << i) == 0 { -1 } else { 1 });
            if v[0] * v[1] + v[6] * v[7] >= 0 && v.iter().sum::<i64>().abs() <= t {
                total += 1;
                sum += (v[0] + t * v[3] - v[6]).pow(2);
            }
        }
        cases.push((format!("Place independent uniform spins a,b,c,d,e,f,g,h in {{-1,1}} at the vertices of a cube. The interaction score is ab+gh. Given that this score is at least 0 and the sum of all spins is between -{t} and {t} inclusive, find the conditional mean of (a+{t}d-g)^2."),ratio(sum,total)));

        let mut sum = 0;
        let mut total = 0;
        for mut k in 0..6561 {
            let v: [i64; 8] = std::array::from_fn(|_| {
                let x = k % 3 - 1;
                k /= 3;
                x
            });
            let [a, b, c, d, e, f, g, h] = v;
            if v.iter().filter(|&&x| x != 0).count() == 4
                && a + c + e + g > 0
                && [c - d, e - f, g - h] == [a - b; 3]
            {
                sum += (a + t * b + c + g).pow(2);
                total += 1;
            }
        }
        cases.push((format!("Each of the four sides of a square has two signed currents, one in each direction. The clockwise and counterclockwise pairs in cyclic order are (a,b),(c,d),(e,f),(g,h). Choose uniformly from assignments in {{-1,0,1}}^8 with equal net clockwise current on every side, exactly four nonzero currents and a+c+e+g>0. Find the expectation of (a+{t}b+c+g)^2."),ratio(sum,total)));
    }
    super::inferred_declarations::compare(cases)
}
