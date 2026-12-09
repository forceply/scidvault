//! Native SCID 3/4 reader, public API candidate under qualification.
//!
//! No supported format or public driver capabilities are declared until
//! independent qualification and complete logical coverage are established.
#![forbid(unsafe_code)]
// Internal implementation is deliberately not exported before qualification.
#[allow(dead_code)]
mod codec;
#[allow(dead_code)]
mod source;

#[allow(dead_code)]
mod metadata_projection;

#[allow(dead_code)]
mod search;

#[allow(dead_code)]
mod tree;

#[allow(dead_code)]
mod annotations;

#[allow(dead_code)]
mod postings;

#[allow(dead_code)]
mod native_pages;

#[allow(dead_code)]
mod logical_reader;

#[allow(dead_code)]
mod driver;

#[allow(dead_code)]
mod opening;

// Research only: no production source dispatch or public profile.
#[cfg(test)]
#[allow(dead_code)]
#[path = "research/scid5.rs"]
mod scid5_research;

#[allow(dead_code)]
mod ranking;

// The candidate facade exposes logical ChessDB capabilities, not physical
// codec modules. Publication remains disabled pending qualification.
pub use chessdb;
pub use codec::TextEncoding;
pub use driver::{Database, Driver, Scratch, Session};
pub use logical_reader::Coverage;
pub use source::Limits;
