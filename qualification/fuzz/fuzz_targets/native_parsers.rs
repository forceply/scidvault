#![no_main]
#[allow(dead_code)]
#[path = "../../../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../../../src/research/scid5.rs"]
mod si5;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&kind, bytes)) = data.split_first() else {
        return;
    };
    match kind % 8 {
        0 => {
            let mut scratch = codec::Scratch::default();
            let a = codec::scan(bytes, &mut scratch, |_| {});
            let b = codec::scan_cancelable(bytes, &mut scratch, Some(&|| false), |_| {});
            assert_eq!(a, b);
            assert!(codec::scan(&[0, 0, 15], &mut scratch, |_| {}).is_ok());
        }
        1 => {
            let mut scratch = codec::AnnotationScratch::default();
            let a = codec::scan_annotated(bytes, &mut scratch, |_| {});
            let b = codec::scan_annotated_cancelable(bytes, &mut scratch, Some(&|| false), |_| {});
            assert_eq!(a, b);
            assert!(codec::scan_annotated(&[0, 0, 15], &mut scratch, |_| {}).is_ok());
        }
        2 => {
            if let Ok(index) = codec::Index::parse(bytes) {
                for i in 0..index.len() {
                    let h = index.view(i).unwrap();
                    let e = h.decode();
                    assert_eq!(h.location(), (e.offset, e.length));
                    assert_eq!(h.name_ids(), [e.white, e.black, e.event, e.site, e.round]);
                    assert_eq!(h.home_pawn_data(), e.home_pawn_data);
                    let _ = index.record(i, bytes);
                }
            }
        }
        3 => {
            if let Ok(names) = codec::Names::parse_bounded(bytes, 1 << 20) {
                assert!(names.retained_bytes() <= 1 << 20);
                for k in 0..4 {
                    for i in 0..names.count(k) {
                        assert!(names.get(k, i as u32).is_some());
                    }
                }
            }
        }
        4 | 5 => {
            let variant = kind % 8 == 5;
            let mut scratch = codec::AnnotationScratch::default();
            let a =
                codec::scan_annotated_with_variant::<true>(bytes, &mut scratch, variant, |_| {});
            let b = codec::scan_annotated_variant_cancelable::<true>(
                bytes,
                &mut scratch,
                variant,
                Some(&|| false),
                |_| {},
            );
            assert_eq!(a, b);
            assert!(
                codec::scan_annotated_with_variant::<true>(
                    &[0, 0, 15],
                    &mut scratch,
                    false,
                    |_| {}
                )
                .is_ok()
            );
        }
        6 => {
            if let Ok(index) = si5::Index::parse(bytes) {
                for id in 0..index.len() {
                    let view = index.view(id).unwrap();
                    let row = view.decode();
                    assert_eq!(row.encode().unwrap(), bytes[id * 56..(id + 1) * 56]);
                    assert_eq!(view.ids(), row.ids);
                    assert_eq!(view.location(), (row.offset, row.length));
                    if let Ok(range) = row.body_range(bytes.len() as u64) {
                        assert!(range.end <= bytes.len() as u64);
                        assert!(range.start < range.end);
                    }
                }
            }
        }
        _ => {
            let bounded = si5::Names::parse_bounded(bytes, 32768, 1 << 20);
            let cancelable = si5::Names::parse_cancelable(bytes, 32768, 1 << 20, Some(&|| false));
            match (bounded, cancelable) {
                (Ok(a), Ok(b)) => {
                    assert!(a.retained_span_bytes().unwrap() <= 1 << 20);
                    for kind in 0..4 {
                        let mut id = 0;
                        while let Some(raw) = a.get(kind, id) {
                            assert_eq!(b.get(kind, id), Some(raw));
                            id += 1;
                        }
                        assert!(b.get(kind, id).is_none());
                    }
                    assert_eq!(a.info().collect::<Vec<_>>(), b.info().collect::<Vec<_>>());
                }
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("SI5 cancellable and ordinary name admission differ"),
            }
        }
    }
});
