//! P12/P13: measured marginal value of existing certified material bounds.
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
    query::{Cancellation, PageRequest, QueryPages},
    read::{Database as DatabaseContract, SearchCount},
    record::Cancel,
};
use driver5::room2_midlate::exact_query;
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
    let cancel = Cancel::default();
    let db = driver5::Database5::open(
        &path,
        source5::Limits::default(),
        codec::TextEncoding::Utf8,
        &cancel,
    )?;
    db.read(&cancel,|s|{
        let targets=s.midlate_targets()?;
        let mut expected=Vec::new();
        for t in &targets {
            let q=exact_query(&t.board)?;
            let now=Instant::now();
            let count=s.query_count(&q)?;
            let ns=now.elapsed().as_nanos();
            assert!(count>0&&count<=1000,"target outside sparse diagnostic scope");
            let page=s.page(&q,&PageRequest::new(count as usize)?.with_total(),Cancellation::default())?;
            assert_eq!(page.exact_total,Some(count));
            assert!(page.next.is_none());
            assert!(page.ids.contains(&chessdb::GameId(t.source_id as u64)));
            expected.push((q,count,ns,page.ids));
        }
        let now=Instant::now();s.prepare_reachability(1<<20)?;let reach_ns=now.elapsed().as_nanos();
        let now=Instant::now();s.prepare_material(1<<20)?;let material_ns=now.elapsed().as_nanos();
        println!("{{\"status\":\"midlate-certificate-diagnostic\",\"reachability_prepare_ns\":{reach_ns},\"material_prepare_ns\":{material_ns},\"reachability_info\":{:?},\"material_info\":{:?},\"targets\":[",{let (a,b)=s.reachability_info().unwrap();[a,b]},{let (a,b)=s.material_info().unwrap();[a,b]});
        for (i,(t,(q,count,unprepared_ns,ids))) in targets.iter().zip(expected).enumerate(){
            assert_eq!(s.query_count(&q)?,count);
            if i!=0{println!(",");}
            print!("{{\"label\":\"{}\",\"source_id\":{},\"ply\":{},\"fen\":{:?},\"matches\":{count},\"unprepared_count_ns\":{unprepared_ns},\"samples\":[",t.label,t.source_id,t.ply,t.board.to_fen());
            let mut first=true;
            for pair in 0..pairs {
                for material in if (pair+i)%2==0{[false,true]}else{[true,false]} {
                    let now=Instant::now();let result=s.midlate_scan(&q,material)?;let ns=now.elapsed().as_nanos();
                    assert_eq!(result.ids,ids);
                    if !first{print!(",");} first=false;
                    print!("{{\"pair\":{pair},\"material\":{material},\"ns\":{ns},\"eligible\":{},\"reachability_rejected\":{},\"additional_material_rejected\":{},\"validated_bodies\":{}}}",result.eligible,result.reachability_rejected,result.additional_material_rejected,result.validated_bodies);
                }
            }
            print!("]}}");
        }
        println!("]}}");Ok(())
    })?;
    Ok(())
}
