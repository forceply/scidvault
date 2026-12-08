#![no_main]
#[allow(dead_code)]
#[path = "../../../src/codec.rs"]
mod codec;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((&kind, bytes)) = data.split_first() else {
        return;
    };
    match kind % 4 {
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
        _ => {
            if let Ok(names) = codec::Names::parse_bounded(bytes, 1 << 20) {
                assert!(names.retained_bytes() <= 1 << 20);
                for k in 0..4 {
                    for i in 0..names.count(k) {
                        assert!(names.get(k, i as u32).is_some());
                    }
                }
            }
        }
    }
});
