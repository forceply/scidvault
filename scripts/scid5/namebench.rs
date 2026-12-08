// Diagnostic-only benchmark, compiled against independent physical revisions.
// The hosted harness copies each pinned codec alongside this file.
#[allow(dead_code)]
mod scid5;

use std::{hint::black_box, time::Instant};

fn feed(mut state: u64, bytes: &[u8]) -> u64 {
    for &byte in bytes {
        state = (state ^ u64::from(byte)).wrapping_mul(1099511628211);
    }
    state
}

fn fingerprint(names: &scid5::Names<'_>) -> u64 {
    let mut hash = 14695981039346656037;
    for kind in 0..4 {
        let mut id = 0u32;
        while let Some(raw) = names.get(kind, id) {
            hash = feed(hash, &[kind as u8]);
            hash = feed(hash, &u64::try_from(raw.len()).unwrap().to_le_bytes());
            hash = feed(hash, raw);
            id += 1;
        }
    }
    for raw in names.info() {
        hash = feed(hash, &[4]);
        hash = feed(hash, &u64::try_from(raw.len()).unwrap().to_le_bytes());
        hash = feed(hash, raw);
    }
    hash
}

fn parse<'a>(bytes: &'a [u8], count: usize) -> scid5::Names<'a> {
    #[cfg(candidate_bounded)]
    { scid5::Names::parse_bounded(bytes, count, 256 * 1024 * 1024).unwrap() }
    #[cfg(not(candidate_bounded))]
    { scid5::Names::parse(bytes, count).unwrap() }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let bytes = std::fs::read(args.next().expect("namebase")).unwrap();
    let count: usize = args.next().unwrap().parse().unwrap();
    let samples: usize = args.next().unwrap().parse().unwrap();
    let warm = parse(&bytes, count);
    let digest = fingerprint(&warm);
    drop(warm);
    let mut timings = Vec::with_capacity(samples);
    for _ in 0..samples {
        let start = Instant::now();
        let names = parse(black_box(&bytes), count);
        black_box(&names);
        timings.push(start.elapsed().as_nanos());
        drop(names);
    }
    println!("{{\"fingerprint\":\"{digest:016x}\",\"samples_ns\":{timings:?}}}");
}
