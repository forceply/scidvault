//! Native SCID driver under development.
//!
//! No supported format or public driver capabilities are declared until
//! independent qualification and complete logical coverage are established.
#![forbid(unsafe_code)]
// Internal implementation is deliberately not exported before qualification.
#[allow(dead_code)]
mod codec;
#[allow(dead_code)]
mod source;
