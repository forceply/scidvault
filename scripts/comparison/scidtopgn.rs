//! Isolated executable adapter for the GPL library; never linked to ScidVault.
use scidtopgn::{Database,GameMove,shakmaty::CastlingMode};
use std::{hint::black_box,path::PathBuf,time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path=PathBuf::from(std::env::args_os().nth(1).expect("index"));
    let verify=std::env::args().nth(2).as_deref()==Some("verify");
    let start=Instant::now();
    let mut db=Database::open_read_only(path)?;
    let opened=start.elapsed().as_nanos();
    let start=Instant::now();
    let mut mainline=0u64;
    let mut all=0u64;
    for id in 0..db.num_games() {
        let game=db.get_game(id)?;
        all+=game.moves.iter().filter(|n|n.move_data.is_some()).count() as u64;
        let mut at=game.first_move;
        while let Some(i)=at {
            let node=&game.moves[i];
            if let Some(m)=node.move_data {
                mainline+=1;
                if verify {match m {
                    GameMove::Null => print!("0000 "),
                    GameMove::Move(m) => print!("{} ",m.to_uci(CastlingMode::Standard)),
                }}
            }
            at=node.next;
        }
        if verify {println!();}
        black_box(game);
    }
    if !verify {println!("{{\"games\":{},\"mainline\":{},\"all_moves\":{},\"open_ns\":{},\"scan_ns\":{}}}",db.num_games(),mainline,all,opened,start.elapsed().as_nanos());}
    Ok(())
}
