//! External comparison adapter; no algorithm changes to Brett.
use brett::scid::{ScidLibrary,write_database};
use std::{path::PathBuf,time::Instant};
fn main()->anyhow::Result<()>{
    let mut args=std::env::args_os().skip(1);
    let input=PathBuf::from(args.next().expect("index"));
    let dest=PathBuf::from(args.next().expect("new destination directory"));
    let t=Instant::now();
    let db=ScidLibrary::open(input)?;
    let open=t.elapsed().as_nanos();
    std::fs::create_dir(&dest)?;
    let t=Instant::now();
    let report=write_database(&dest.join("database.si4"),"", (0..db.len()).map(|i|db.load(i)))?;
    let elapsed=t.elapsed().as_nanos();
    let mut bytes=0;
    for ext in ["si4","sn4","sg4"]{bytes+=std::fs::metadata(dest.join(format!("database.{ext}")))?.len();}
    println!("{{\"records\":{},\"open_ns\":{open},\"copy_ns\":{elapsed},\"bytes\":{bytes}}}",report.games);
    Ok(())
}
