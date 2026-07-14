//! # const-str-safe
//! Compile-time string utilities in `#[forbid(unsafe_code)]` Rust with zero
//! dependencies.

#![forbid(unsafe_code)]

#[doc(hidden)]
pub mod concat;
