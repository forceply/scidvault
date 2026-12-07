//! Isolated executable adapter for GPL reference; physical blob decode only.
use chess_scid_rw::{si4::{index,namebase},game_blob};
use std::{hint::black_box,path::PathBuf,time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path=PathBuf::from(std::env::args_os().nth(1).expect("index"));
    let verify=std::env::args().nth(2).as_deref()==Some("verify");
    let start=Instant::now();
    let idx=std::fs::read(&path)?;
    let header=index::read_header(&idx)?;
    let entries=index::read_all_entries(&idx,&header)?;
    let names=namebase::read_namebase(&std::fs::read(path.with_extension("sn4"))?)?;
    let data=std::fs::read(path.with_extension("sg4"))?;
    black_box(&names);
    let opened=start.elapsed().as_nanos();
    let start=Instant::now();
    let mut mainline=0u64;
    for e in &entries {
        let lo=usize::try_from(e.offset)?;
        let hi=lo.checked_add(e.length as usize).ok_or("record range overflow")?;
        let game=game_blob::decode_mainline(data.get(lo..hi).ok_or("record outside data")?)?;
        mainline+=game.move_count() as u64;
        if verify {
            for m in game.history().moves() {print!("{} ",m.to_uci().to_ascii_lowercase());}
            println!();
        }
        black_box(game);
    }
    if !verify {println!("{{\"games\":{},\"mainline\":{},\"all_moves\":null,\"open_ns\":{},\"scan_ns\":{}}}",entries.len(),mainline,opened,start.elapsed().as_nanos());}
    Ok(())
}
