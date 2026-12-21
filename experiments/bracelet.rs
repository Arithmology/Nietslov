use std::collections::BTreeSet;

fn action() -> Vec<[usize; 4]> {
    (0..4)
        .flat_map(|i| [1, 3].map(|s| std::array::from_fn(|j| (i + s * j) % 4)))
        .collect()
}

pub fn question(n: i64, r: i64, power: u32) -> String {
    declare(n, r, power, false)
}

// Use the same relation with a non-positional, strictly dominant order.
// The scale and offset cancel only within each comparison.
pub fn alternate(n: i64, r: i64, power: u32) -> String {
    declare(n, r, power, true)
}

fn declare(n: i64, r: i64, power: u32, expanded: bool) -> String {
    let code = |p: [usize; 4]| {
        let v = p.map(|i| ['h', 'j', 'k', 'l'][i]);
        if expanded {
            let [a, b, c, d] = v;
            let m = n + 1;
            format!("3+2*({a}*{}+{b}*{}+{c}*{m}+{d})", m.pow(3) + 1, m * m)
        } else {
            v.into_iter()
                .fold("0".to_string(), |s, i| format!("({s}*{n}+{i})"))
        }
    };
    let order = action()
        .into_iter()
        .skip(1)
        .map(|p| {
            if expanded {
                format!("{}>=ord", code(p))
            } else {
                format!("ord<={}", code(p))
            }
        })
        .collect::<Vec<_>>()
        .join(" & ");
    let mut defs = String::new();
    for (name, v) in "ABCD".chars().zip("hjkl".chars()) {
        defs.push_str(&format!("let {name}={v}^{power}; "));
    }
    let guard = if expanded && power == 2 && r.isqrt().pow(2) == r {
        let t = r.isqrt();
        // Exercise both split inequalities and redundant rotated guards.
        format!("h+j>{t} & h+{t}>j & j+{t}>h & det([[2*B,B+C-{r}],[B+C-{r},2*C]])>0")
    } else {
        format!("{}*(A+B)>(A-B)^2+{}", 2 * r, r * r)
    };
    format!("Space h,j,k,l in 1..{n}; {defs}let s=A+C; let t=B+D; let g=A*C*(t-s)+B*D*(s-t)+{}*(A*C+B*D)-{r}*s*t+{}*(s+t)-{}; let ord={}; where {guard} & g>0 & max(h,j,k,l)={n} & {order}; count",2*r,r*r,2*r.pow(3),code([0,1,2,3]))
}

// Test the two original inequalities directly on every tuple. Deduplicate
// their images as arrays, without a radix encoding or any interval cut.
pub fn control(n: i64, r: i64, power: u32) -> (usize, usize) {
    let mut orbits = BTreeSet::new();
    for mut id in 0..n.pow(4) {
        let v: [i64; 4] = std::array::from_fn(|_| {
            let x = id % n + 1;
            id /= n;
            x
        });
        if !v.contains(&n) {
            continue;
        }
        let [a, b, c, d] = v.map(|x| x.pow(power));
        if (a + b - r).pow(2) >= 4 * a * b {
            continue;
        }
        let u = a + c;
        let w = b + d;
        if (a * c - b * d) * (w - u) + r * (2 * (a * c + b * d) - u * w) + r * r * (u + w - 2 * r)
            <= 0
        {
            continue;
        }
        let mut key = v;
        for mut image in [v, [v[3], v[2], v[1], v[0]]] {
            for _ in 0..4 {
                image.rotate_left(1);
                key = key.min(image);
            }
        }
        orbits.insert(key);
    }
    let ties = orbits
        .iter()
        .filter(|v| v.iter().filter(|&&a| a == n).count() > 1)
        .count();
    (orbits.len(), ties)
}
