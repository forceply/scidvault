//! External benchmark adapter: uses Brett's unchanged public SCID accelerator.
use brett::scid::ScidLibrary;
use std::{hint::black_box,path::PathBuf,time::Instant};
fn main()->anyhow::Result<()>{
    let mut args=std::env::args().skip(1);
    let path=PathBuf::from(args.next().expect("index"));
    let kind=args.next().expect("kind");
    let value=args.next().expect("name");
    let start=Instant::now();
    let db=ScidLibrary::open(path)?;
    let open_ns=start.elapsed().as_nanos();
    let acc=db.accelerator().expect("Brett accelerator unavailable");
    let start=Instant::now();
    let id=match kind.as_str(){"player"=>db.player_id_for_name(&value),"event"=>db.event_id_for_title(&value),_=>panic!("kind")};
    let resolve_ns=start.elapsed().as_nanos();
    let posting=id.map_or(&[][..],|id|if kind=="player"{acc.player_games(id)}else{acc.event_games(id)});
    let mut out=Vec::new();
    let mut samples=Vec::new();
    out.extend_from_slice(posting);
    out.dedup();
    let expected=out.clone();
    for _ in 0..31{
        let start=Instant::now();
        out.clear();out.extend_from_slice(posting);out.dedup();
        black_box(&out);
        samples.push(start.elapsed().as_nanos());
        assert_eq!(out,expected);
    }
    println!("{{\"games\":{},\"open_ns\":{open_ns},\"resolve_ns\":{resolve_ns},\"ids\":{:?},\"samples_ns\":{:?}}}",db.len(),expected,samples);
    Ok(())
}
