// External chess-scid-rw adapter, only compiled in the upstream checkout.
// The pinned implementation is mainline-only, never ranked as full tree.
use chess_scid_rw::{si5::{index,namebase},game_blob};
use std::{path::PathBuf,time::Instant,hint::black_box};
fn byte(h:&mut u64,b:u8){*h=(*h^u64::from(b)).wrapping_mul(1099511628211);}
fn num(h:&mut u64,n:u64){for b in n.to_le_bytes(){byte(h,b);}}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let p=PathBuf::from(std::env::args_os().nth(1).ok_or("index")?);
    assert_eq!(std::env::args().nth(2).as_deref(),Some("mainline"));
    let t=Instant::now();
    let entries=index::read_all_entries(&std::fs::read(&p)?)?;
    let names=namebase::read_namebase(&std::fs::read(p.with_extension("sn5"))?)?;
    let data=std::fs::read(p.with_extension("sg5"))?;
    black_box(&names);
    let open_ns=t.elapsed().as_nanos();
    let t=Instant::now();
    let (mut h,mut moves)=(14695981039346656037u64,0u64);
    for (i,e) in entries.iter().enumerate(){
        byte(&mut h,b'G');num(&mut h,i as u64);
        let lo=usize::try_from(e.offset)?;
        let hi=lo.checked_add(e.length as usize).ok_or("range")?;
        let game=game_blob::decode_mainline(data.get(lo..hi).ok_or("record")?)?;
        for m in game.history().moves(){
            let u=m.to_uci().to_ascii_lowercase();
            byte(&mut h,b'M');num(&mut h,u.len() as u64);
            for b in u.bytes(){byte(&mut h,b);}
            moves+=1;
        }
        byte(&mut h,b'Z');
        black_box(game);
    }
    println!(r#"{{"records":{},"moves":{moves},"comments":0,"nags":0,"variations":0,"digest":"{h:016x}","open_ns":{open_ns},"scan_ns":{}}}"#,entries.len(),t.elapsed().as_nanos());
    Ok(())
}
