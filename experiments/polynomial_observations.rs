//! Independent checks for integral data and coefficients.
use crate::Result;
use num_rational::Ratio;
use serde_json::{json, Value};

pub fn study() -> Result<Value> {
    let mut cases = vec![];
    for k in 1i64..=6 {
        let v = |x: i64| json!(x.to_string());
        // Integrate three powers separately. In the next family V=1-w/k,
        // so U=1+(k-1/k)w. The spline is the single quadratic k*x^2.
        cases.push((
            format!("Calculate the integral from 0 to 3 of ({k}u-1)^2 du."),
            v(9 * k * k - 9 * k + 3),
        ));
        cases.push((format!("Define D(w)=1+{k}w+w^2. Real polynomials U,V have degree at most one, V(0)=1, and all coefficients of degrees zero through two in V(w)D(w)-U(w) vanish. Determine U(1)-V(1)."),v(k)));
        cases.push((format!("A C² cubic spline on [1,5] consists of polynomials of degree at most 3 on [1,4] and [4,5]. It interpolates (1,{k}), (4,{}), (5,{}) and has slopes {} and {} at the two endpoints. Compute the integral of its squared second derivative from 1 to 5.",16*k,25*k,2*k,10*k),v(16*k*k)));
        // Substitute y=tan(t) and multiply by cos(t)^n. Bernstein's
        // inequality bounds each unit projection's derivative by n.
        // Re and Im of (1+iy)^n realize it. For the weighted energy
        // Legendre polynomials diagonalize the form with eigenvalues j(j+1).
        let n = k + 3;
        cases.push((format!("Three real polynomials A,B,C of degree at most {n} satisfy A(y)^2+B(y)^2+C(y)^2=(1+y^2)^{n} identically. Maximize A'(0)^2+B'(0)^2+C'(0)^2."),v(n*n)));
        cases.push((format!("On [-1,1] a real polynomial g of degree at most {} has integral of g^2 equal to one. The integrals of u^jg vanish for j from 0 to {}. Minimize the integral of (1-u^2)(g')^2 on the same interval.",k+2,k-1),v(k*(k+1))));
        // The three conditions already fix the quadratic. Compute the
        // L2 error directly using the inner products of three monomials.
        let m = k + 2;
        let a = Ratio::from_integer(3) - Ratio::new(6, m + 1);
        let residual = [
            (2, a),
            (1, Ratio::from_integer(1) - a),
            (m, Ratio::from_integer(-1)),
        ];
        let mut err = Ratio::from_integer(0);
        for (i, x) in residual {
            for (j, y) in residual {
                err += x * y / (i + j + 1);
            }
        }
        cases.push((format!("Approximate y^{m} on [0,1] by a real polynomial q of degree at most two with q(0)=0, q(1)=1 and integral 1/{}. Find the minimum integral of (q-y^{m})^2.",m+1),json!(err.to_string())));
    }
    super::inferred_declarations::compare(cases)
}
