//! Exact linear, relational and finite representations.
pub mod affine;
pub mod closure;
pub mod construction;
pub mod exclusion;
pub mod finite;
pub mod goal;
pub mod grid;
pub mod history;
pub mod induction;
pub mod interactions;
pub mod linear;
pub mod manifest;
pub mod operator;
pub mod relation;
pub mod renewal;
pub mod sweep;
pub mod transfer;

pub use num_bigint::{BigInt as Int, BigUint as Nat};
pub use num_rational::BigRational as Rational;
pub type Result<T> = std::result::Result<T, String>;
pub mod api;
#[cfg(feature = "research")]
#[path = "../experiments/native.rs"]
pub mod experiments;
pub mod lean;
pub mod polynomial;
pub mod questions;
pub mod reduction;
#[cfg(feature = "research")]
pub mod research;
pub mod wire;
pub use api::{execute, Session};
