//! Paired shared default vs native specialized loop using one exact contract.
#[allow(dead_code)]
#[path = "../src/annotations.rs"]
mod annotations;
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    GameId, MoveNumbering,
    query::{
        BoardAtom, Cancellation, ExactPosition, Expr, PositionSearch, Query, RecordAtom,
        VariationScope, Window,
    },
};
use codec::{Index, Names};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    hint::black_box,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
    time::Instant,
};
struct Count;
static ALLOC: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        ALLOC.fetch_add(1, Relaxed);
        BYTES.fetch_add(l.size(), Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        ALLOC.fetch_add(1, Relaxed);
        BYTES.fetch_add(n, Relaxed);
        unsafe { System.realloc(p, l, n) }
    }
}
#[global_allocator]
static GLOBAL: Count = Count;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = PathBuf::from(std::env::args_os().nth(1).ok_or("SCID4 index")?);
    let raw = std::fs::read(&path)?;
    let index = Index::parse(&raw)?;
    let names = Names::parse(&std::fs::read(path.with_extension("sn4"))?)?;
    let games = std::fs::read(path.with_extension("sg4"))?;
    let b =
        gigachess::fen::parse_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1")?;
    let target = ExactPosition::from_board(&b);
    let q = Query::new(Expr::atom(RecordAtom::Exists(PositionSearch::new(
        Expr::atom(BoardAtom::Exact(target.clone())),
        Window::new(
            1,
            u16::MAX,
            1,
            MoveNumbering::Relative,
            VariationScope::Mainline,
        )?,
    )?)));
    let plan = search::compile(&q)?;
    let mut executor = search::Executor::shared(&plan);
    let mut auto = search::Executor::new(&plan);
    let mut native = codec::Scratch::default();
    let mut count = 0;
    for id in 0..index.len() {
        let h = index.view(id).ok_or("header")?;
        let body = index.record(id, &games)?;
        let a = executor.matches(
            GameId(id as u64),
            h,
            &names,
            || Ok(body),
            Cancellation::default(),
        )?;
        let b = search::native_exact(h, body, &target, &mut native)?;
        assert_eq!(a, b, "record {id}");
        assert_eq!(
            a,
            auto.matches(
                GameId(id as u64),
                h,
                &names,
                || Ok(body),
                Cancellation::default()
            )?,
            "auto {id}"
        );
        count += usize::from(a);
    }
    println!(
        "{{\"records\":{},\"matches\":{},\"samples\":[",
        index.len(),
        count
    );
    for pair in 0..11 {
        for j in 0..3 {
            let mode = (if pair % 2 == 0 {
                j + pair
            } else {
                2 - j + pair
            }) % 3;
            let start_alloc = ALLOC.load(Relaxed);
            let start_bytes = BYTES.load(Relaxed);
            let now = Instant::now();
            let mut checksum = 0u64;
            for id in 0..index.len() {
                let h = black_box(index.view(id).ok_or("header")?);
                let body = index.record(id, &games)?;
                let yes = if mode == 0 {
                    executor.matches(
                        GameId(id as u64),
                        h,
                        &names,
                        || Ok(body),
                        Cancellation::default(),
                    )?
                } else if mode == 1 {
                    auto.matches(
                        GameId(id as u64),
                        h,
                        &names,
                        || Ok(body),
                        Cancellation::default(),
                    )?
                } else {
                    search::native_exact(h, body, &target, &mut native)?
                };
                if yes {
                    checksum += id as u64 + 1;
                }
            }
            let ns = now.elapsed().as_nanos();
            let allocations = ALLOC.load(Relaxed) - start_alloc;
            let bytes = BYTES.load(Relaxed) - start_bytes;
            black_box(checksum);
            if pair != 0 || j != 0 {
                println!(",");
            }
            println!(
                "{{\"pair\":{pair},\"mode\":\"{}\",\"ns\":{ns},\"allocations\":{allocations},\"allocation_bytes\":{bytes},\"checksum\":{checksum}}}",
                ["chessdb-forced", "automatic", "native-specialized"][mode]
            );
        }
    }
    println!("]}}");
    Ok(())
}
