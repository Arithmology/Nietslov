// Directed dyadic enclosures with 36 fractional bits. All finite endpoints
// fit in signed 64 bits, so addition and multiplication fit in i128.
// An unrepresentable result propagates and cannot authorize a comparison.
use num_integer::Roots;
use std::ops::{Add, Div, Mul, Neg, Sub};
const BITS: u32 = 36;
const ONE: i128 = 1i128 << BITS;
const BAD: I = I(1, 0);
#[derive(Clone, Copy, Debug)]
pub struct I(i128, i128);

pub fn int(n: usize) -> I {
    I::new(n as i128 * ONE, n as i128 * ONE)
}
pub const ONE_I: I = I(ONE, ONE);
pub const ZERO: I = I(0, 0);
impl I {
    fn new(lo: i128, hi: i128) -> Self {
        if lo < i64::MIN as i128 || hi > i64::MAX as i128 || lo > hi {
            BAD
        } else {
            I(lo, hi)
        }
    }
    pub fn valid(self) -> bool {
        self.0 <= self.1
    }
    pub fn positive(self) -> bool {
        self.valid() && self.0 > 0
    }
    pub fn max(self, b: I) -> I {
        if self.valid() && b.valid() {
            I(self.0.max(b.0), self.1.max(b.1))
        } else {
            BAD
        }
    }
    pub fn sq(self) -> I {
        if !self.valid() {
            return BAD;
        }
        let (a, b) = (self.0 * self.0, self.1 * self.1);
        let lo = if self.0 <= 0 && self.1 >= 0 {
            0
        } else {
            a.min(b)
        };
        I::new(lo >> BITS, (a.max(b) + ONE - 1) >> BITS)
    }
    // Only called on expressions already known to be nonnegative.
    pub fn sqrt(self) -> I {
        if !self.valid() || self.1 < 0 {
            return BAD;
        }
        I::new((self.0.max(0) * ONE).isqrt(), (self.1 * ONE).isqrt() + 1)
    }
    pub fn cbrt(self) -> I {
        if !self.valid() || self.0 < 0 {
            return BAD;
        }
        let floor = |v: i128| -> Option<i128> {
            let h = v.checked_mul(ONE * ONE)?;
            Some(h.cbrt())
        };
        match (floor(self.0), floor(self.1)) {
            (Some(a), Some(b)) => I::new(a, b + 1),
            _ => BAD,
        }
    }
    pub fn midpoint_key(self) -> i128 {
        self.0 + self.1
    }
}
impl Neg for I {
    type Output = Self;
    fn neg(self) -> Self {
        Self::new(-self.1, -self.0)
    }
}
impl Add for I {
    type Output = Self;
    fn add(self, b: I) -> Self {
        if self.valid() && b.valid() {
            Self::new(self.0 + b.0, self.1 + b.1)
        } else {
            BAD
        }
    }
}
impl Sub for I {
    type Output = Self;
    fn sub(self, b: I) -> Self {
        self + (-b)
    }
}
impl Mul for I {
    type Output = Self;
    fn mul(self, b: I) -> Self {
        if !self.valid() || !b.valid() {
            return BAD;
        }
        let (a, c, d, e) = (self.0 * b.0, self.0 * b.1, self.1 * b.0, self.1 * b.1);
        Self::new(
            a.min(c).min(d).min(e) >> BITS,
            (a.max(c).max(d).max(e) + ONE - 1) >> BITS,
        )
    }
}
impl Div for I {
    type Output = Self;
    fn div(self, b: I) -> Self {
        if !b.positive() {
            return BAD;
        }
        self * I::new(ONE * ONE / b.1, (ONE * ONE + b.0 - 1) / b.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_tangencies_and_adjacent_dyadics() {
        for n in [
            0,
            1,
            ONE / 8 - 1,
            ONE / 8,
            ONE / 8 + 1,
            ONE - 1,
            ONE,
            ONE + 1,
            2 * ONE,
        ] {
            let v = I::new(n, n);
            let I(a, b) = v.cbrt();
            assert!(a.pow(3) <= n * ONE * ONE && b.pow(3) >= n * ONE * ONE);
            let I(a, b) = v.sqrt();
            assert!(a * a <= n * ONE && b * b >= n * ONE);
        }
        let edge = ONE_I / int(8);
        let z = edge.cbrt();
        let slope = ONE_I / (int(2) * z.sq()) - ONE_I;
        assert!(slope.0 <= ONE && slope.1 >= ONE);
        let value = z + edge * slope;
        assert!(value.0 <= 5 * ONE / 8 && value.1 >= 5 * ONE / 8);
    }

    #[test]
    fn invalid_arithmetic_never_proves_a_sign() {
        for v in [
            ONE_I / ZERO,
            (-ONE_I).sqrt(),
            I::new(i64::MAX as i128, i64::MAX as i128).sq(),
            BAD.max(ONE_I),
        ] {
            assert!(!v.valid());
            assert!(!(v + ONE_I).positive());
            assert!(!(-v).positive());
        }
    }
}
