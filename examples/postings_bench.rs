//! Same exact name predicate, shared scan vs resolved native scan vs CSR.
//! One result list per query; construction and name resolution are separate.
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
#[path = "../src/postings.rs"]
mod postings;
#[allow(dead_code)]
#[path = "../src/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../src/tree.rs"]
mod tree;
use chessdb::{
    GameId,
    metadata::TextField,
    query::{Cancellation, Expr, MetadataAtom, Query, RecordAtom},
    text::TextMatch,
};
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let kind = args.next().ok_or("kind")?;
    let start = Instant::now();
    let raw = std::fs::read(&path)?;
    let index = codec::Index::parse(&raw)?;
    let names = codec::Names::parse(&std::fs::read(path.with_extension("sn4"))?)?;
    let open_ns = start.elapsed().as_nanos();
    if kind == "choose" {
        // Actual corpus names, not fabricated benchmark keys.
        let h = index.view(0).ok_or("empty corpus")?;
        let [w, _, e, _, _] = h.name_ids();
        println!("{}", std::str::from_utf8(names.get(0, w).ok_or("player")?)?);
        println!("{}", std::str::from_utf8(names.get(1, e).ok_or("event")?)?);
        return Ok(());
    }
    let player = match kind.as_str() {
        "player" => true,
        "event" => false,
        _ => return Err("invalid kind".into()),
    };
    let value = args.next().ok_or("name")?;
    let mode = args.next().ok_or("mode")?;
    let atom = |field| {
        Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
            field,
            mode: TextMatch::Exact,
            value: value.clone(),
        }))
    };
    let query = Query::new(if player {
        atom(TextField::White).or(atom(TextField::Black))
    } else {
        atom(TextField::Event)
    });
    let plan = search::compile(&query)?;
    let mut shared = search::Executor::shared(&plan);
    let start = Instant::now();
    let resolved = postings::resolve(&names, usize::from(!player), &value, TextMatch::Exact)?
        .ok_or("undecodable names")?;
    let resolve_ns = start.elapsed().as_nanos();
    let start = Instant::now();
    let postings = if mode == "csr" {
        Some(postings::Postings::build(
            &index,
            &names,
            512 << 20,
            Cancellation::default(),
        )?)
    } else {
        None
    };
    let build_ns = start.elapsed().as_nanos();
    let mut out = Vec::new();
    let mut run = |out: &mut Vec<u32>| -> Result<(), Box<dyn std::error::Error>> {
        out.clear();
        match mode.as_str() {
            "shared" => {
                for id in 0..index.len() {
                    let h = index.view(id).ok_or("header")?;
                    if shared.matches(
                        GameId(id as u64),
                        h,
                        &names,
                        || panic!("metadata touched body"),
                        Cancellation::default(),
                    )? {
                        out.push(id as u32);
                    }
                }
            }
            "resolved" => {
                for id in 0..index.len() {
                    let h = index.view(id).ok_or("header")?;
                    if h.flags() & 8 != 0 {
                        continue;
                    }
                    let [w, b, e, _, _] = h.name_ids();
                    if if player {
                        resolved.binary_search(&w).is_ok() || resolved.binary_search(&b).is_ok()
                    } else {
                        resolved.binary_search(&e).is_ok()
                    } {
                        out.push(id as u32);
                    }
                }
            }
            "csr" => {
                let p = postings.as_ref().unwrap();
                for &id in &resolved {
                    out.extend_from_slice(if player { p.player(id) } else { p.event(id) });
                }
                if resolved.len() > 1 {
                    out.sort_unstable();
                    out.dedup();
                }
            }
            _ => return Err("invalid mode".into()),
        }
        Ok(())
    };
    run(&mut out)?;
    let expected = out.clone();
    let mut samples = Vec::new();
    for _ in 0..31 {
        let start = Instant::now();
        run(&mut out)?;
        black_box(&out);
        samples.push(start.elapsed().as_nanos());
        assert_eq!(out, expected);
    }
    println!(
        "{{\"games\":{},\"open_ns\":{open_ns},\"resolve_ns\":{resolve_ns},\"build_ns\":{build_ns},\"posting_bytes\":{},\"resolved_ids\":{},\"ids\":{:?},\"samples_ns\":{:?}}}",
        index.len(),
        postings.as_ref().map_or(0, |p| p.bytes()),
        resolved.len(),
        expected,
        samples
    );
    Ok(())
}
