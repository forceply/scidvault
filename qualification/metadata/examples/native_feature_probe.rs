//! Development-only measurement of native vs portable metadata evaluation.
#[allow(dead_code)]
#[path = "../../../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../../../src/metadata_projection.rs"]
mod metadata_projection;
use chessdb::metadata::{Fact, MetadataView, NumberField};
use codec::{Index, Names};
use metadata_projection::HeaderView;
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};

struct Counting;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
// Instrumentation only: exact forwarding to the system allocator.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        BYTES.fetch_add(size, Relaxed);
        unsafe { System.realloc(p, layout, size) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

fn native(e: codec::Entry) -> bool {
    e.flags & 8 == 0
        && e.white_rating_type == 0
        && e.black_rating_type == 0
        && (2000..=4000).contains(&e.white_elo)
        && (2000..=4000).contains(&e.black_elo)
}
fn raw_native(e: codec::IndexRecord<'_>) -> bool {
    let (w, b) = e.rating_words();
    e.flags() & 8 == 0 && (2000..=4000).contains(&w) && (2000..=4000).contains(&b)
}
fn view_match(view: &HeaderView<'_>) -> bool {
    view.state() == chessdb::lifecycle::RecordState::Active
        && matches!(view.number(NumberField::WhiteElo),Fact::Value(v) if v>=2000)
        && matches!(view.number(NumberField::BlackElo),Fact::Value(v) if v>=2000)
}
fn measure(
    index: &Index<'_>,
    names: &Names,
    mode: usize,
    iterations: usize,
) -> (u128, usize, usize, u64) {
    let alloc0 = ALLOCS.load(Relaxed);
    let bytes0 = BYTES.load(Relaxed);
    let now = Instant::now();
    let mut result = 0;
    for _ in 0..iterations {
        for id in 0..index.len() {
            let entry = black_box(index).view(id).unwrap();
            let yes = match mode {
                0 => native(entry.decode()),
                1 => raw_native(entry),
                2 => view_match(&HeaderView::new(entry, names)),
                _ => unreachable!(),
            };
            if yes {
                result += id as u64 + 1;
            }
        }
        black_box(result);
    }
    (
        now.elapsed().as_nanos(),
        ALLOCS.load(Relaxed) - alloc0,
        BYTES.load(Relaxed) - bytes0,
        result,
    )
}
fn main() {
    let path = PathBuf::from(std::env::args_os().nth(1).expect("SCID4 index"));
    let raw = std::fs::read(&path).unwrap();
    let index = Index::parse(&raw).unwrap();
    let names = Names::parse(&std::fs::read(path.with_extension("sn4")).unwrap()).unwrap();
    let mut matched = 0usize;
    for id in 0..index.len() {
        let r = index.view(id).unwrap();
        let e = r.decode();
        let v = HeaderView::new(r, &names);
        assert_eq!(native(e), raw_native(r));
        assert_eq!(native(e), view_match(&v), "direct view mismatch at {id}");
        matched += usize::from(native(e));
    }
    let iterations = 1000;
    println!(
        "{{\"records\":{},\"matches\":{},\"iterations_per_sample\":{},\"samples\":[",
        index.len(),
        matched,
        iterations
    );
    for round in 0..3 {
        for j in 0..3 {
            let mode = (if round % 2 == 0 {
                j + round
            } else {
                2 - j + round
            }) % 3;
            let (ns, allocs, bytes, sum) = measure(&index, &names, mode, iterations);
            if round != 0 || j != 0 {
                print!(",");
            }
            println!(
                "{{\"round\":{round},\"mode\":\"{}\",\"ns\":{ns},\"allocations\":{allocs},\"allocation_bytes\":{bytes},\"result_checksum\":{sum}}}",
                ["native-decoded", "native-raw", "typed-view"][mode]
            );
        }
    }
    println!("]}}");
}
