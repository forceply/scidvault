//! P27: scoped prepared versus unchanged interactive explorer operations.
#[allow(dead_code)]
#[path = "../src/annotations.rs"]
mod annotations;
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/driver.rs"]
mod driver;
#[allow(dead_code)]
#[path = "../src/driver5.rs"]
mod driver5;
#[allow(dead_code)]
#[path = "../src/logical_reader.rs"]
mod logical_reader;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/native_pages.rs"]
mod native_pages;
#[allow(dead_code)]
#[path = "../src/opening.rs"]
mod opening;
#[allow(dead_code)]
#[path = "../src/postings.rs"]
mod postings;
#[allow(dead_code)]
#[path = "../src/ranking.rs"]
mod ranking;
#[allow(dead_code)]
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    metadata::TextField,
    query::{
        ExactPosition, Expr, MetadataAtom, OpeningRows, OpeningStatistics, PageRequest, Query,
        RecordAtom, Sort,
    },
    read::{
        Database as DatabaseContract, OpeningCount, OpeningRows as RowsContract,
        OpeningStatistics as StatsContract,
    },
    record::{Cancel, Error},
    text::TextMatch,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, PartialEq, Eq)]
struct Output {
    count: u64,
    stats: OpeningStatistics,
    pages: Vec<OpeningRows>,
}

fn timed<T>(op: impl FnOnce() -> Result<T>) -> Result<(T, u128)> {
    let start = Instant::now();
    let value = black_box(op()?);
    Ok((value, start.elapsed().as_nanos()))
}

// One count diagnostic (not necessary after statistics), stats, three ranked
// pages using the existing cursor, another sort, then the fast ID-only page.
fn interactive(
    q: &Query,
    target: &ExactPosition,
    count: impl Fn() -> Result<u64>,
    stats: impl Fn() -> Result<OpeningStatistics>,
    page: impl Fn(&Query, &ExactPosition, &PageRequest) -> Result<OpeningRows>,
) -> Result<(Output, Vec<u128>)> {
    let (count, ns) = timed(count)?;
    let mut timings = vec![ns];
    let (stats, ns) = timed(stats)?;
    timings.push(ns);
    let ranked = q.clone().with_sort(Sort::StrongestDescending);
    let mut request = PageRequest::new(20)?.with_total();
    let mut pages = Vec::new();
    for _ in 0..3 {
        let (p, ns) = timed(|| page(&ranked, target, &request))?;
        timings.push(ns);
        let next = p.page.next.clone();
        pages.push(p);
        if let Some(cursor) = next {
            request = PageRequest::new(20)?.after(cursor);
        } else {
            break;
        }
    }
    for sort in [Sort::DateDescending, Sort::Id] {
        let q = q.clone().with_sort(sort);
        let (p, ns) = timed(|| page(&q, target, &PageRequest::new(20)?))?;
        timings.push(ns);
        pages.push(p);
    }
    assert_eq!(count, stats.total);
    Ok((
        Output {
            count,
            stats,
            pages,
        },
        timings,
    ))
}

fn rss() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|n| n.parse().ok())
        })
        .unwrap_or(0)
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let pairs: usize = args
        .next()
        .ok_or("pairs")?
        .to_str()
        .ok_or("pairs")?
        .parse()?;
    assert!(pairs >= 3);
    let limits = source5::Limits::default();
    let source = source5::Source::open(&path, limits, codec::TextEncoding::Utf8, None)?;
    let player = source.read(None, |s| {
        let row = s.row(0).ok_or(codec::Error::InvalidIndex)?;
        let raw = s
            .names()
            .get(0, row.ids()[0])
            .ok_or(codec::Error::InvalidName)?;
        Ok(std::str::from_utf8(raw)
            .map_err(|_| codec::Error::InvalidName)?
            .to_owned())
    })?;
    drop(source);
    let cancel = Cancel::default();
    let db = driver5::Database5::open(&path, limits, codec::TextEncoding::Utf8, &cancel)?;
    let root = ExactPosition::from_board(&gigachess::Board::startpos());
    let opening = ExactPosition::from_board(&gigachess::fen::parse_fen(
        "rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq - 2 4",
    )?);
    let all = Query::new(Expr::True);
    let filtered = Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
        field: TextField::White,
        value: player,
        mode: TextMatch::Exact,
    })));
    let budget = 32usize << 20;
    println!(
        "{{\"status\":\"prepared-explorer-diagnostic\",\"row_size\":{},\"row_budget_bytes\":{budget},\"pairs\":{pairs},\"workloads\":[",
        std::mem::size_of::<chessdb::query::ExplorerRow>()
    );
    db.read(&cancel,|s|{
        let mut seed=0x79cdb42b_u64;
        for (index,(label,q,target)) in [
            ("dense-root",&all,&root),("sparse-opening",&all,&opening),("sparse-player",&filtered,&root)
        ].into_iter().enumerate(){
            let direct=||interactive(q,target,||s.opening_count(q,target),||s.opening_statistics(q,target),|q,t,r|s.opening_rows(q,t,r));
            // Untimed warmup and output parity reference; each subsequent
            // operation compares full typed aggregate, rows and cursor.
            let (expected,_)=direct()?;
            assert!(expected.count>0,"empty workload {label}");
            if index!=0 {println!(",");}
            let page_labels=(0..expected.pages.len()-2).map(|n|format!("ranked-page-{}",n+1)).collect::<Vec<_>>();
            let mut labels=vec!["count".to_owned(),"statistics".to_owned()];
            labels.extend(page_labels); labels.extend(["date-page".to_owned(),"id-page".to_owned()]);
            print!("{{\"workload\":\"{label}\",\"matches\":{},\"buckets\":{},\"operations\":{labels:?},\"samples\":[",expected.count,expected.stats.continuations.len());
            let mut first=true;
            for pair in 0..pairs {
                seed^=seed<<13; seed^=seed>>7; seed^=seed<<17;
                let order=if seed&1==0 {[false,true]} else {[true,false]};
                for prepared in order {
                    let before=rss();
                    let (out,times,prep,capacity,retained,drop_ns)=if prepared {
                        let (p,prep)=timed(||s.prepare_explorer_diagnostic(q,target,budget))?;
                        let capacity=p.retained_row_bytes();
                        let retained=rss();
                        let (out,times)=interactive(q,target,||p.count(),||p.statistics(),|q,t,r|p.page(q,t,r))?;
                        let t=Instant::now(); drop(p);
                        (out,times,prep,capacity,retained,t.elapsed().as_nanos())
                    } else {
                        let (out,times)=direct()?;
                        (out,times,0,0,before,0)
                    };
                    assert_eq!(out,expected,"{label} pair {pair}");
                    if !first {print!(",");} first=false;
                    print!("{{\"pair\":{pair},\"prepared\":{prepared},\"prepare_ns\":{prep},\"operation_ns\":{times:?},\"retained_row_bytes\":{capacity},\"rss_before_kib\":{before},\"rss_prepared_kib\":{retained},\"drop_ns\":{drop_ns}}}");
                }
            }
            print!("]}}");
        }
        Ok(())
    })?;
    println!("]}}");
    Ok(())
}
