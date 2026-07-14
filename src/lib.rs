//! # `const-str-safe`
//!
//! Compile-time string utilities in `#![no_std]` and `#![forbid(unsafe_code)]` Rust
//! with zero dependencies.

#![forbid(unsafe_code)]
#![no_std]

#[doc(hidden)]
pub mod concat;

#[doc(hidden)]
pub mod case;
