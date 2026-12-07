//! External development adapter; upstream Brett is built without algorithm edits.
use brett::scid::ScidLibrary;
use std::{hint::black_box, path::PathBuf, time::Instant};
fn main() -> anyhow::Result<()> {
    let path = PathBuf::from(std::env::args_os().nth(1).expect("index"));
    let verify = std::env::args().nth(2).as_deref() == Some("verify");
    let start=Instant::now();
    let db=ScidLibrary::open(path)?;
    let opened=start.elapsed().as_nanos();
    let start=Instant::now();
    let mut mainline=0u64;
    let mut all=0u64;
    for id in 0..db.len() {
        let game=db.load(id)?;
        mainline+=game.mainline_len() as u64;
        all+=game.nodes.iter().filter(|n|n.mv.is_some()).count() as u64;
        if verify {
            let mut at=0;
            while let Some(&next)=game.nodes[at].children.first() {
                print!("{} ",game.nodes[next].mv.as_ref().expect("move").uci.to_ascii_lowercase());
                at=next;
            }
            println!();
        }
        black_box(game);
    }
    if !verify {
        println!("{{\"games\":{},\"mainline\":{},\"all_moves\":{},\"open_ns\":{},\"scan_ns\":{}}}",db.len(),mainline,all,opened,start.elapsed().as_nanos());
    }
    Ok(())
}
