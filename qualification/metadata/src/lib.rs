//! Development-only compile/conformance proof against proposed ChessDB.
//! No dependency on this candidate enters the publishable driver.
#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../../../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../../../src/metadata_projection.rs"]
mod metadata_projection;
