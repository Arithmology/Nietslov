//! Do equal totals suffice when positions may only be used once?
use crate::Result;
use serde_json::Value;

pub fn study() -> Result<Value> {
    let inputs = [
        // Two unordered partitions into triples, six orders of the
        // triples and six orders inside each of them.
        ("Space draw a,b,c,d,e,f,g,h,j from 1..9; let t=a+b+c; where d+e+f=t & g+h+j=t; count", Some("2592")),
        // Each group needs one of each value. The three copies of
        // each value are distinct draw positions, giving (3!)^6.
        ("Space draw a,b,c,d,e,f,g,h,j from [-1,-1,-1,0,0,0,1,1,1]; let t=a+b+c; where t=d+e+f & t=g+h+j; count", Some("46656")),
        // Two assignments of covers, with 3! possible orders on each axis.
        ("Space draw a,b,c,d,e,f,g,h,j from -4..4; let t=a+b+c; where d+e+f=t & g+h+j=t & a+d+g=t & b+e+h=t & c+f+j=t; count", Some("72")),
        ("Space draw a,b,c,d,e,f,g,h,j from 1..9; let t=a+b+c; where d+e+f=t & g+h+j=t & a+d+g=t & b+e+h=t & c+f+j=t & a+e+j=t; count", Some("24")),
        ("Space draw a,b,c,d,e,f,g,h,j from 1..9; let t=a+b+c; where d+e+f=t & g+h+j=t & a+d+g=t & b+e+h=t & c+f+j=t & a+e+j=t & c+e+g=t; count", Some("8")),
        // The entire draw cannot split into three equal integer totals.
        ("Space draw a,b,c,d,e,f,g,h,j from [1,2,3,4,5,6,7,8,10]; let t=a+b+c; where d+e+f=t & g+h+j=t; count", Some("0")),
    ];
    super::certified_reductions::check(&inputs)
}
