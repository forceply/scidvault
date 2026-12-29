// Separate GPL API consumer, not linked into ScidVault.
use chess_scid_rw::{si4::{database::{Si4Database,Si4Paths}},si5::{database::{Si5Database,Si5Paths}}};
use std::{path::Path,io::{Write,BufWriter},fs::File,time::Instant};
fn main()->Result<(),Box<dyn std::error::Error>>{
let a=std::env::args().collect::<Vec<_>>();
let start=Instant::now();
let file=Path::new(&a[2]);
let mut w=BufWriter::with_capacity(1<<20,File::create(&a[3])?);
macro_rules! emit{($db:expr)=>{{
 let db=$db;let opened=start.elapsed().as_nanos();let t=Instant::now();let n=db.game_count();
 let ids:Vec<usize>=if a[4]=="all"{(0..n).collect()}else{a[4].split(',').map(|s|s.parse::<usize>().unwrap()-1).collect()};
 for id in &ids{let p=db.game_pgn(*id)?;w.write_all(p.as_bytes())?;w.write_all(b"\n\n")?;}
 w.flush()?;println!("{{\"records\":{},\"open_ns\":{},\"export_and_flush_ns\":{},\"bytes\":{}}}",ids.len(),opened,t.elapsed().as_nanos(),std::fs::metadata(&a[3])?.len());
}}}
if a[1]=="SCID4"{emit!(Si4Database::open(&Si4Paths::from_index_path(file))?);}else{emit!(Si5Database::open(&Si5Paths::from_index_path(file))?);}
Ok(())
}

