//! Exact opcode-resolution diagnostic using sampled pre-move states.
//! Not a complete traversal benchmark; samples are independently verified.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;

use codec::room2_resolution::Samples;
use std::{path::PathBuf, time::Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let pairs: usize = args
        .next()
        .ok_or("pairs")?
        .to_str()
        .ok_or("pairs")?
        .parse()?;
    let t = Instant::now();
    let db = source5::Source::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    let open_ns = t.elapsed().as_nanos();
    let t = Instant::now();
    let samples = db.read(None, |s| {
        let mut reader = s.sequential(1 << 20)?;
        let mut scratch = codec::Scratch::default();
        let mut samples = Samples::new();
        for i in 0..s.len() {
            let r = reader.record_input(i)?;
            samples.collect(r.body(), r.row_view().chess960(), &mut scratch)?;
        }
        Ok(samples)
    })?;
    let prepare_ns = t.elapsed().as_nanos();
    samples.verify()?;
    let expected = samples.pass::<false, false>()?;
    assert_eq!(samples.pass::<true, false>()?, expected);
    assert_eq!(samples.pass::<false, true>()?, expected);
    assert_eq!(samples.pass::<true, true>()?, expected);
    print!(
        "{{\"status\":\"sampled-native-opcode-resolution\",\"open_ns\":{open_ns},\"prepare_ns\":{prepare_ns},\"physical_moves\":{},\"sample_count\":{},\"extensions\":{},\"sampled_extensions\":{},\"retained_capacity_bytes\":{},\"digest\":\"{expected:016x}\",\"samples\":[",
        samples.physical_moves,
        samples.samples.len(),
        samples.extensions,
        samples.sampled_extensions,
        samples.capacity_bytes()
    );
    let modes = [
        "prepacked-word",
        "resolve-native-word",
        "prepacked-checked-transition",
        "native-checked-transition",
    ];
    let mut seed = 0x3fd5a621e97b8c41u64;
    let mut first = true;
    for pair in 0..pairs {
        let mut order = [0, 1, 2, 3];
        for j in (1..order.len()).rev() {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            order.swap(j, (seed % (j as u64 + 1)) as usize);
        }
        for mode in order {
            let t = Instant::now();
            let digest = match mode {
                0 => samples.pass::<false, false>()?,
                1 => samples.pass::<true, false>()?,
                2 => samples.pass::<false, true>()?,
                3 => samples.pass::<true, true>()?,
                _ => unreachable!(),
            };
            let ns = t.elapsed().as_nanos();
            assert_eq!(digest, expected);
            if !first {
                print!(",");
            }
            first = false;
            print!(
                "{{\"pair\":{pair},\"mode\":\"{}\",\"ns\":{ns}}}",
                modes[mode]
            );
        }
    }
    println!("]}}");
    Ok(())
}
