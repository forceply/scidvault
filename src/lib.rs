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

// Internal SI5 source foundation; no public profile before acceptance.
#[allow(dead_code)]
#[path = "research/scid5.rs"]
mod scid5_research;

#[allow(dead_code)]
mod source5;

#[allow(dead_code)]
mod ranking;
