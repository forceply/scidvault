//! Deterministic parser robustness/property checks on synthetic inputs.
use super::*;

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}
#[test]
fn generated_parser_inputs_and_scratch_reuse() {
    let mut seed = 0x5c1d_2026_1208_u64;
    let mut scratch = Scratch::default();
    let mut annotated = AnnotationScratch::default();
    // Valid empty and one-move bodies, including annotation.
    let bodies: [&[u8]; 3] = [
        &[0, 0, 15],
        &[0, 0, 0xcf, 15],
        &[0, 0, 0xcf, 12, 15, b'x', 0],
    ];
    let mut accepted = 0;
    for i in 0..20000 {
        let mut bytes = match i % 4 {
            0 => vec![0; (next(&mut seed) % 256) as usize],
            j => bodies[j - 1].to_vec(),
        };
        if i % 4 == 0 {
            for b in &mut bytes {
                *b = next(&mut seed) as u8;
            }
        } else {
            match next(&mut seed) % 3 {
                0 => {
                    let j = (next(&mut seed) as usize) % bytes.len();
                    bytes[j] = next(&mut seed) as u8;
                }
                1 => bytes.truncate((next(&mut seed) as usize) % (bytes.len() + 1)),
                _ => bytes.push(next(&mut seed) as u8),
            }
        }
        let a = scan(&bytes, &mut scratch, |_| {});
        let b = scan_cancelable(&bytes, &mut scratch, Some(&|| false), |_| {});
        assert_eq!(a, b, "physical input {i}");
        let a = scan_annotated(&bytes, &mut annotated, |_| {});
        let b = scan_annotated_cancelable(&bytes, &mut annotated, Some(&|| false), |_| {});
        assert_eq!(a, b, "annotated input {i}");
        accepted += usize::from(a.is_ok());
        // Failed input must not leave stale decoder state.
        assert!(scan(&[0, 0, 15], &mut scratch, |_| {}).is_ok());
        assert!(scan_annotated(&[0, 0, 15], &mut annotated, |_| {}).is_ok());
    }
    assert!(accepted > 0 && accepted < 20000);
    for version in [300u16, 400] {
        let header = if version == 400 { 182 } else { 128 };
        let width = if version == 400 { 47 } else { 46 };
        let mut raw = vec![0; header + width];
        raw[..8].copy_from_slice(b"Scid.si\0");
        raw[8..10].copy_from_slice(&version.to_be_bytes());
        raw[16] = 1;
        for _ in 0..8192 {
            for b in &mut raw[header..] {
                *b = next(&mut seed) as u8;
            }
            let index = Index::parse(&raw).unwrap();
            let h = index.view(0).unwrap();
            let entry = h.decode();
            assert_eq!(h.location(), (entry.offset, entry.length));
            assert_eq!(
                h.name_ids(),
                [
                    entry.white,
                    entry.black,
                    entry.event,
                    entry.site,
                    entry.round
                ]
            );
            assert_eq!(h.home_pawn_data(), entry.home_pawn_data);
            let _ = index.record(0, &[0; 128]);
            assert!(index.raw_entry(usize::MAX).is_none());
        }
    }
    let mut valid = vec![0; 36];
    valid[..8].copy_from_slice(b"Scid.sn\0");
    valid[14] = 2;
    valid.extend_from_slice(&[0, 0, 1, 3, b'a', b'b', b'c', 0, 1, 1, 3, 2, b'd']);
    for i in 0..10000 {
        let mut bytes = valid.clone();
        let j = (next(&mut seed) as usize) % bytes.len();
        bytes[j] = next(&mut seed) as u8;
        if i % 4 == 0 {
            bytes.truncate((next(&mut seed) as usize) % (bytes.len() + 1));
        }
        if let Ok(names) = Names::parse_bounded(&bytes, 4096) {
            assert!(names.retained_bytes() <= 4096);
            for k in 0..4 {
                for id in 0..names.count(k) {
                    assert!(names.get(k, id as u32).is_some());
                }
            }
        }
    }
}
