//! Baseline diagnostic only. Match the external C++ sink without PGN/SAN.
#[allow(dead_code)]
#[path = "../src/codec.rs"]
mod codec;
#[allow(dead_code)]
#[path = "../src/logical_reader.rs"]
mod logical_reader;
#[allow(dead_code)]
#[path = "../src/metadata_projection.rs"]
mod metadata_projection;
#[allow(dead_code)]
#[path = "../src/source.rs"]
mod source;
#[allow(dead_code)]
#[path = "../src/source5.rs"]
mod source5;
use std::{path::PathBuf, time::Instant};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let path = PathBuf::from(args.next().ok_or("index")?);
    let pairs: usize = args
        .next()
        .ok_or("pairs")?
        .to_str()
        .ok_or("pairs")?
        .parse()?;
    assert!(pairs > 0);
    let db = source5::Source::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        None,
    )?;
    db.read(None,|s|{
        print!("{{\"records\":{},\"workloads\":[",s.len());
        for (i,stride) in [1,4,16,64,256,1024].into_iter().enumerate(){
            let ids=(0..s.len()).step_by(stride).collect::<Vec<_>>();
            if i!=0{print!(",");}
            print!("{{\"stride\":{stride},\"selected\":{},\"samples\":[",ids.len());
            let mut expected=None;
            for pair in 0..pairs{
                for j in 0..3{
                    let mode=(pair+j)%3;
                    let t=Instant::now();
                    let mut fixed=s.sequential(1<<20)?;
                    let mut adaptive=s.adaptive(1<<20)?;
                    let mut scratch=source5::Scratch::default();
                    let mut digest=0xcbf29ce484222325u64;
                    let mut len=0usize;
                    for &id in &ids{
                        let bytes=match mode {0=>fixed.record_bytes(id)?,1=>adaptive.record_bytes(id)?,_=>s.record_bytes(id,&mut scratch)?};
                        len+=bytes.len();
                        for &b in bytes{digest=(digest^u64::from(b)).wrapping_mul(1099511628211);}
                    }
                    let ns=t.elapsed().as_nanos();
                    if let Some(prev)=expected{assert_eq!((digest,len),prev);}else{expected=Some((digest,len));}
                    if pair!=0||j!=0{print!(",");}
                    let mode=["fixed","adaptive","positional"][mode];
                    print!("{{\"pair\":{pair},\"mode\":\"{mode}\",\"ns\":{ns},\"bytes\":{len},\"digest\":\"{digest:016x}\"}}");
                }
            }
            print!("]}}");
        }
        println!("]}}");
        Ok(())
    })?;
    Ok(())
}
