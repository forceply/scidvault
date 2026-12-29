use chessdb::{metadata::NumberField,query::{ExactPosition,Expr,MetadataAtom,Query,RecordAtom},read::{Database as _,OpeningCount,SearchCount},record::{Cancel,Error}};
fn main() {
 let c=Cancel::default();let db=scidvault::Database::open(std::path::Path::new("tmp/unsupported-fixture/data.si5"),scidvault::Options::default(),&c).unwrap();
 let p=Expr::atom(RecordAtom::Metadata(MetadataAtom::Number{field:NumberField::MainlinePlies,min:Some(1),max:None}));let q=Query::new(p.clone());let root=ExactPosition::from_board(&gigachess::Board::startpos());
 let a=db.read(&c,|s|s.query_count(&q)).unwrap_err();let b=db.read(&c,|s|s.opening_count(&q,&root)).unwrap_err();assert!(matches!(a,Error::Unsupported(_)));assert!(matches!(b,Error::Unsupported(_)));assert_eq!(db.read(&c,|s|s.query_count(&Query::new(Expr::False.and(p.clone())))).unwrap(),0);assert_eq!(db.read(&c,|s|s.opening_count(&Query::new(Expr::False.and(p)),&root)).unwrap(),0);println!("exact count: {a:?}; exact opening: {b:?}; false-left short circuit=0 in both");
}
