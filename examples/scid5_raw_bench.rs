//! Equivalent scalar extraction and digest, not a complete SI5 reader.
#[allow(dead_code)]
#[path = "../src/research/scid5.rs"]
mod si5;
use std::{fs, hint::black_box, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).ok_or("index")?;
    let start = Instant::now();
    let data = fs::read(path)?;
    let load_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    let index = si5::Index::parse(&data).map_err(|e| format!("{e:?}"))?;
    let (mut a, mut b) = (2166136261u32, 0x9e3779b9u32);
    for id in 0..index.len() {
        for v in index.view(id).ok_or("row")?.scalar_fields() {
            // All bits, including the upper 15 offset bits. Identical
            // unsigned 32-bit arithmetic in the external JS harness.
            for word in [v as u32, (v >> 32) as u32] {
                a = (a ^ word).wrapping_mul(16777619);
                b = b.wrapping_add(word).rotate_left(5) ^ 0x85ebca6b;
            }
        }
    }
    black_box((a, b));
    let scan_ns = start.elapsed().as_nanos();
    println!(
        r#"{{"rows":{},"fields":32,"digest":"{a:08x}{b:08x}","load_ns":{load_ns},"scan_ns":{scan_ns}}}"#,
        index.len()
    );
    Ok(())
}
