// SPDX-License-Identifier: MIT
// Test the installed public registry APIs, not private ScidVault internals.
use chessdb::{
    GameId, MoveNumbering,
    metadata::{TextField, TextMatch, PlayerSide, RatingKind},
    query::{self as q, QueryPages},
    read::{Database as _, OpeningCount, OpeningRows, OpeningStatistics, PreparedOpening, PreparedOpeningExplorer, RecordBrowse, RecordRead, RecordStream},
    record::{Cancel, Game, Line, Error},
};
use gigachess::{Board,Move};
use pgnvault_core::{policy::NullMovePolicy,writer::CanonicalWriterConfig};
use pgnvault_driver::interchange::{read_pgn_games,write_pgn_game,PgnInterchangeConfig};
use scidvault::{Database,Options};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{fs::File,io::{BufReader,BufWriter,Write},path::Path,time::Instant,hint::black_box,collections::BTreeMap};

const TARGETS:[(&str,&str);3]=[
    ("root","rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"),
    ("e4","rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1"),
    ("sicilian","rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2"),
];
fn ns(t:Instant)->u64 { t.elapsed().as_nanos().try_into().unwrap() }
fn ids(ids:&[GameId])->Vec<u64>{ids.iter().map(|i|i.0+1).collect()}
fn write_ids(dir:&Path,label:&str,values:impl IntoIterator<Item=u64>)->std::io::Result<()> {
    let mut f=BufWriter::new(File::create(dir.join(format!("native-{label}.ids")))?);
    for id in values {writeln!(f,"{id}")?;} f.flush()
}
fn sample(reps:usize,mut f:impl FnMut()->Value)->Value {
    let t=Instant::now();let expected=f();let first=ns(t);
    let mut samples=Vec::new();
    for _ in 0..reps{let t=Instant::now();let out=black_box(f());samples.push(ns(t));assert_eq!(out,expected);}
    json!({"output":expected,"first_ns":first,"samples_ns":samples})
}
fn uci(board:&Board,m:Move)->String {
    use gigachess::move_event::{MoveAction,MoveEvent};
    match MoveEvent::from_validated(board,m).map(|x|x.action){
        Some(MoveAction::Piece{from,to,castle_rook:Some(_),..})=>Move::quiet(from,to).to_string(),
        _=>m.to_string()
    }
}
fn decode(path:&Path,verify:bool)->Result<(),Box<dyn std::error::Error>> {
    let c=Cancel::default();let t=Instant::now();let db=Database::open(path,Options::default(),&c)?;let open=ns(t);
    let t=Instant::now();let mut mainline=0u64;let mut all=0u64;let mut games=0u64;
    db.read(&c,|session|{
        session.stream_records(q::Eligibility::Games,|r|{
            let game=r.record.game;
            mainline+=game.line.moves.len() as u64;all+=counts(&game.line).0;games+=1;
            if verify {
                let mut board=game.start.board()?;
                for n in &game.line.moves {
                    let mov=Move::from_word(n.word);
                    print!("{} ",uci(&board,mov));
                    board.play(mov).map_err(|e|Error::Invalid(format!("{e:?}")))?;
                }
                println!();
            }
            black_box(game);Ok::<(),Error>(())
        }).map_err(|e|Error::Invalid(e.to_string()))?;Ok(())
    })?;
    if !verify{println!("{}",json!({"games":games,"mainline":mainline,"all_moves":all,"open_ns":open,"scan_ns":ns(t)}));}
    Ok(())
}
fn rows_output(count:u64,stats:&q::OpeningStatistics,rows:&q::OpeningRows,board:&Board)->Value {
    let mut continuations=BTreeMap::new();
    for (word,a) in &stats.continuations {
        let v=word.map(|w|uci(board,Move::from_word(w))).unwrap_or("(end)".into());
        continuations.insert(v,a.count);
    }
    assert_eq!(count,stats.total);assert_eq!(rows.page.exact_total,Some(count));
    json!({"count":count,"ids":ids(&rows.page.ids),"continuations":continuations})
}
fn query(path:&Path,dir:&Path,event:&str,reps:usize,certified:bool)->Result<(),Box<dyn std::error::Error>>{
    let c=Cancel::default();let t=Instant::now();let db=Database::open(path,Options::default(),&c)?;let open=ns(t);
    let all=q::Query::new(q::Expr::True);let rq=q::PageRequest::new(25)?.with_total();
    let event_query=q::Query::new(q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Text{
        field:TextField::Event,value:event.into(),mode:TextMatch::Exact
    })));
    let elo=q::Query::new(q::Expr::atom(q::RecordAtom::Metadata(q::MetadataAtom::Rating{
        side:PlayerSide::White,kind:RatingKind::ELO,min:Some(2500),max:None
    })));
    let mut results=serde_json::Map::new();
    let mut certificate_ns=0;let mut postings_ns=0;
    if certified {
        let t=Instant::now();
        db.read(&c,|s|s.prepare_reachability_with_workers(16*1024*1024,2))?;
        certificate_ns=ns(t);
        let t=Instant::now();
        db.read(&c,|s|s.prepare_postings(128*1024*1024))?;
        postings_ns=ns(t);
    }
    let browse=sample(reps,||db.read(&c,|s|{
        let p=s.browse(q::Eligibility::Games,&rq)?;
        Ok(json!({"count":p.exact_total.unwrap(),"ids":ids(&p.ids)}))
    }).unwrap());
    results.insert("browse_all".into(),browse);
    for (label,query) in [("all",all.clone()),("event",event_query),("elo2500",elo)] {
        let r=sample(reps,||db.read(&c,|s|{let p=s.page(&query,&rq,q::Cancellation::default())?;
          Ok(json!({"count":p.exact_total.unwrap(),"ids":ids(&p.ids)}))}).unwrap());
        let expected=r["output"]["count"].as_u64().unwrap();
        let values=db.read(&c,|s|{let mut v=Vec::new();let mut req=q::PageRequest::new(1000)?;
            loop{let p=s.page(&query,&req,q::Cancellation::default())?;v.extend(ids(&p.ids));if let Some(next)=p.next{req=q::PageRequest::new(1000)?.after(next)}else{break}}
            Ok(v)})?;
        assert_eq!(values.len() as u64,expected);write_ids(dir,label,values)?;
        results.insert(label.into(),r);
    }
    for (label,fen) in TARGETS {
        let board=gigachess::fen::parse_fen(fen)?;
        let target=q::ExactPosition::from_board(&board);
        let position=q::Query::new(q::Expr::atom(q::RecordAtom::Exists(q::PositionSearch::new(q::Expr::atom(q::BoardAtom::Exact(target.clone())),q::Window::new(1,u16::MAX,1,MoveNumbering::Relative,q::VariationScope::Mainline)?)?)));
        let raw=sample(reps,||db.read(&c,|s|{let p=s.page(&position,&rq,q::Cancellation::default())?;
            Ok(json!({"count":p.exact_total.unwrap(),"ids":ids(&p.ids)}))}).unwrap());
        let opening=sample(reps,||db.read(&c,|s|{let count=s.opening_count(&all,&target)?;let stats=s.opening_statistics(&all,&target)?;let rows=s.opening_rows(&all,&target,&rq)?;Ok(rows_output(count,&stats,&rows,&board))}).unwrap());
        let t=Instant::now();
        let prepared=db.read(&c,|s|s.prepare_opening(&all,&target,Default::default()))?;
        let prep=ns(t);let bytes=prepared.retained_bytes();
        let mut cached=sample(reps,||db.read(&c,|s|{
            let count=s.prepared_opening_count(&prepared)?;
            let stats=s.prepared_opening_statistics(&prepared)?;
            let rows=s.prepared_opening_rows(&prepared,&all,&target,&rq)?;
            Ok(rows_output(count,&stats,&rows,&board))
        }).unwrap());
        assert_eq!(opening["output"],cached["output"]);
        cached["preparation_ns"]=json!(prep);cached["retained_bytes"]=json!(bytes);
        // All ordered memberships and first-occurrence next moves via the
        // public prepared handle, outside ranked/first-page timed samples.
        let (full,cont)=db.read(&c,|s|{
            let mut v=Vec::new();let mut cont=Vec::new();let mut req=q::PageRequest::new(1000)?;
            loop{let p=s.prepared_opening_rows(&prepared,&all,&target,&req)?;
                v.extend(ids(&p.page.ids));for row in p.rows{cont.push((row.id.0+1,row.ply,row.next));}
                if let Some(next)=p.page.next{req=q::PageRequest::new(1000)?.after(next)}else{break}}
            Ok((v,cont))
        })?;
        assert_eq!(full.len() as u64,opening["output"]["count"].as_u64().unwrap());
        assert_eq!(raw["output"]["count"],opening["output"]["count"],"position and opening membership differ");
        assert_eq!(raw["output"]["ids"],opening["output"]["ids"]);
        write_ids(dir,label,full)?;
        let mut f=BufWriter::new(File::create(dir.join(format!("native-{label}.continuations")))?);
        for (id,ply,next) in cont{writeln!(f,"{id}\t{ply}\t{}",next.map(|w|uci(&board,Move::from_word(w))).unwrap_or("(end)".into()))?;}
        f.flush()?;
        results.insert(label.into(),raw);
        results.insert(format!("opening_{label}"),opening);
        results.insert(format!("prepared_{label}"),cached);
    }
    println!("{}",json!({"engine":"scidvault-0.3.1","open_ns":open,"certificate_ns":certificate_ns,"postings_ns":postings_ns,"certificate_workers":if certified {2}else{0},"results":results}));
    Ok(())
}
fn normalize_entity_ids(game:&mut Game)->Result<u64,Error>{
    let mut n=0;
    for e in [&mut game.header.white,&mut game.header.black,&mut game.header.event,&mut game.header.site]{
        if e.id.is_some(){if e.name.is_none(){return Err(Error::Unsupported("unresolved source-local entity ID in PGN"));}e.id=None;n+=1;}
    }Ok(n)
}
fn export(path:&Path,out:&Path,selection:&str)->Result<(),Box<dyn std::error::Error>>{
    let c=Cancel::default();let t=Instant::now();let db=Database::open(path,Options::default(),&c)?;let open=ns(t);
    let mut output=BufWriter::with_capacity(1<<20,File::create(out)?);
    let mut games=0u64;let mut ids=0u64;let mut plies=0u64;
    let t=Instant::now();
    let mut emit=|mut game:Game|->Result<(),Error>{
        ids+=normalize_entity_ids(&mut game)?;
        plies+=u64::from(game.header.mainline_plies);
        write_pgn_game(&game,&mut output,&CanonicalWriterConfig::default(),NullMovePolicy::AllowAnalysis,&c)?;
        games+=1;Ok(())
    };
    if selection=="all"{
        db.read(&c,|s|{
            s.stream_records(q::Eligibility::Games,|r|emit(r.record.game))
                .map_err(|e|Error::Invalid(e.to_string()))?;Ok(())
        })?;
    }else{
        let selected:Vec<u64>=selection.split(',').map(|s|s.parse()).collect::<Result<_,_>>()?;
        db.read(&c,|s|{
            let mut scratch=scidvault::Scratch::default();
            for id in &selected{emit(s.read_record(GameId(id-1),&mut scratch)?.record.game)?;}
            Ok(())
        })?;
    }
    output.flush()?;let elapsed=ns(t);drop(output);
    println!("{}",json!({"records":games,"plies":plies,"source_local_entity_ids_removed":ids,"open_ns":open,"export_and_flush_ns":elapsed,"bytes":std::fs::metadata(out)?.len()}));Ok(())
}
fn counts(l:&Line)->(u64,u64,u64,u64){
    let (mut moves,mut comments,mut nags,mut vars)=(l.moves.len() as u64,l.initial_comments.len() as u64,0,0);
    for n in &l.moves {comments+=(n.annotation.before.len()+n.annotation.after.len()) as u64;nags+=n.annotation.nags.len() as u64;
        for a in &n.alternatives{let (m,c,n,v)=counts(a);moves+=m;comments+=c;nags+=n;vars+=1+v;}}
    (moves,comments,nags,vars)
}
fn semantic(path:&Path)->Result<(),Box<dyn std::error::Error>>{
    let mut body=Sha256::new();let mut mainline=Sha256::new();let mut tags=Sha256::new();let mut roster=Sha256::new();let mut full=Sha256::new();
    let mut totals=[0u64;5];let mut records=0u64;let c=Cancel::default();
    let count=read_pgn_games(BufReader::new(File::open(path)?),&PgnInterchangeConfig::default(),&c,|mut g|{
        // IDs are source-local and never a PGN semantic field. Preserve the
        // complete ordered logical line, comments, NAGs and sibling order.
        normalize_entity_ids(&mut g)?;
        let b=g.start.board()?.to_board96().map_err(|e|Error::Invalid(format!("{e:?}")))?;
        let m=g.line.moves.iter().map(|n|n.word).collect::<Vec<_>>();
        let header=&g.header;
        let rh=json!([header.white.name,header.black.name,header.event.name,header.site.name,header.date,header.round,header.result,header.white_elo,header.black_elo,header.eco]);
        let ln=serde_json::to_vec(&g.line).map_err(|e|Error::Invalid(e.to_string()))?;
        let ht=serde_json::to_vec(&header.tags).map_err(|e|Error::Invalid(e.to_string()))?;
        let ro=serde_json::to_vec(&rh).map_err(|e|Error::Invalid(e.to_string()))?;
        let ma=serde_json::to_vec(&m).map_err(|e|Error::Invalid(e.to_string()))?;
        for (h,parts) in [(&mut body,vec![&b[..],&ln[..]]),(&mut mainline,vec![&b[..],&ma[..]]),(&mut tags,vec![&ht[..]]),(&mut roster,vec![&ro[..]]),(&mut full,vec![&b[..],&ln[..],&ro[..],&ht[..]])]{
            for p in parts{h.update((p.len() as u64).to_le_bytes());h.update(p);}
        }
        records+=1;let (m,c,n,v)=counts(&g.line);totals[0]+=g.line.moves.len() as u64;totals[1]+=m;totals[2]+=c;totals[3]+=n;totals[4]+=v;
        Ok(())
    })?;
    assert_eq!(count,records);
    println!("{}",json!({"records":records,"mainline_plies":totals[0],"all_moves":totals[1],"comments":totals[2],"nags":totals[3],"variations":totals[4],"mainline_sha256":format!("{:x}",mainline.finalize()),"body_sha256":format!("{:x}",body.finalize()),"roster_sha256":format!("{:x}",roster.finalize()),"extra_tags_sha256":format!("{:x}",tags.finalize()),"full_sha256":format!("{:x}",full.finalize())}));
    Ok(())
}
fn main()->Result<(),Box<dyn std::error::Error>>{
    let a=std::env::args().collect::<Vec<_>>();
    match a[1].as_str(){
      "decode"=>decode(Path::new(&a[2]),a.get(3).map(String::as_str)==Some("verify")),
      "query"=>query(Path::new(&a[2]),Path::new(&a[3]),&a[4],a[5].parse()?,a.get(6).map(String::as_str)==Some("certified")),
      "export"=>export(Path::new(&a[2]),Path::new(&a[3]),&a[4]),
      "semantic"=>semantic(Path::new(&a[2])),
      _=>Err("unknown mode".into())
    }
}
