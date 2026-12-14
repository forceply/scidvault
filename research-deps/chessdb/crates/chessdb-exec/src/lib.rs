//! Optional independently usable execution algorithms for native drivers.
#![forbid(unsafe_code)]
pub mod annotation;
pub mod matcher;
pub mod material;
pub mod query;

#[cfg(test)]
mod matcher_tests;
