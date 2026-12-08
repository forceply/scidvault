//! Development-only JSONL oracle bridge. Production writer consumes ChessDB
//! records directly. Independent Python oracle supplies canonical words.
#[allow(dead_code)]
#[path = "../../../src/codec.rs"]
mod codec;
use chessdb::{
    GameId,
    metadata::{
        AdditionalMetadata, EcoCode, EcoExtension, EcoScheme, Fact, PartialDate, RatingCategory,
        RatingKind, RatingSystem, Score,
    },
    record::{
        Annotation, Cancel, Entity, Error, Game, Header, Line, Node, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
use serde_json::Value;
use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};
type Result<T> = std::result::Result<T, Error>;
fn invalid() -> Error {
    Error::Invalid("invalid qualification wire".into())
}
fn strv(v: &Value) -> Result<&str> {
    v.as_str().ok_or_else(invalid)
}
fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}
fn n(v: &Value) -> Result<u16> {
    v.as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .ok_or_else(invalid)
}
fn date(v: &Value) -> Result<PartialDate> {
    let a = v.as_array().ok_or_else(invalid)?;
    if a.len() != 3 {
        return Err(invalid());
    }
    Ok(PartialDate {
        year: n(&a[0])?,
        month: if a[1].is_null() {
            None
        } else {
            Some(u8::try_from(n(&a[1])?).map_err(|_| invalid())?)
        },
        day: if a[2].is_null() {
            None
        } else {
            Some(u8::try_from(n(&a[2])?).map_err(|_| invalid())?)
        },
    })
}
fn texts(v: &Value) -> Result<Vec<String>> {
    v.as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|v| Ok(strv(v)?.to_owned()))
        .collect()
}
fn line(v: &Value) -> Result<Line> {
    let moves = v["moves"]
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|m| {
            Ok(Node {
                word: n(&m["word"])?,
                annotation: Annotation {
                    before: vec![],
                    after: texts(&m["comments"])?,
                    nags: m["nags"]
                        .as_array()
                        .ok_or_else(invalid)?
                        .iter()
                        .map(n)
                        .collect::<Result<_>>()?,
                },
                alternatives: m["alternatives"]
                    .as_array()
                    .ok_or_else(invalid)?
                    .iter()
                    .map(line)
                    .collect::<Result<_>>()?,
            })
        })
        .collect::<Result<_>>()?;
    Ok(Line {
        initial_comments: texts(&v["initial"])?,
        moves,
    })
}
fn record(v: &Value, id: u64) -> Result<PlayableRecord> {
    let h = &v["header"];
    let entity = |key: &str| Entity {
        id: None,
        name: text(&h[key]),
    };
    let line = line(&v["line"])?;
    let tags = h["tags"]
        .as_object()
        .ok_or_else(invalid)?
        .iter()
        .map(|(k, v)| Ok((k.clone(), strv(v)?.to_owned())))
        .collect::<Result<_>>()?;
    let elo = |key: &str| {
        if h[key].is_null() {
            Ok(Fact::Missing)
        } else {
            n(&h[key]).map(|v| {
                if v == 0 {
                    Fact::Missing
                } else {
                    Fact::Value(u32::from(v))
                }
            })
        }
    };
    let game = Game {
        header: Header {
            id: GameId(id),
            white: entity("White"),
            black: entity("Black"),
            event: entity("Event"),
            site: entity("Site"),
            date: date(&h["Date"])?,
            white_elo: elo("WhiteElo")?,
            black_elo: elo("BlackElo")?,
            result: match strv(&h["Result"])? {
                "1-0" => Fact::Value(Score::WhiteWin),
                "0-1" => Fact::Value(Score::BlackWin),
                "1/2-1/2" => Fact::Value(Score::Draw),
                "*" => Fact::Missing,
                _ => return Err(invalid()),
            },
            eco: text(&h["ECO"]),
            round: text(&h["Round"]),
            tags,
            mainline_plies: line.moves.len() as u32,
        },
        start: match text(&v["fen"]) {
            None => Start::Standard,
            Some(fen) => Start::Fen {
                fen,
                chess960: false,
            },
        },
        line,
    };
    let mut a = RecordAttributes::authored(&game)?;
    if let Some(eco) = &game.header.eco {
        let b = eco.as_bytes();
        if b.len() < 3
            || b.len() > 5
            || !(b'A'..=b'E').contains(&b[0])
            || !b[1].is_ascii_digit()
            || !b[2].is_ascii_digit()
        {
            return Err(invalid());
        }
        let code =
            u16::from(b[0] - b'A') * 100 + u16::from(b[1] - b'0') * 10 + u16::from(b[2] - b'0');
        let extension = if b.len() > 3 {
            if !b[3].is_ascii_lowercase() || b.len() == 5 && !(b'1'..=b'4').contains(&b[4]) {
                return Err(invalid());
            }
            Some(EcoExtension {
                scheme: EcoScheme::Scid,
                subdivision: 1 + 5 * (b[3] - b'a') + if b.len() == 5 { b[4] - b'0' } else { 0 },
            })
        } else {
            None
        };
        a.eco = Fact::Value(EcoCode { code, extension });
    }
    let mut extra = AdditionalMetadata::default();
    if !h["EventDate"].is_null() {
        extra.event_date = Fact::Value(date(&h["EventDate"])?);
    }
    for (i, side) in ["White", "Black"].iter().enumerate() {
        for (suffix, system, category) in [
            ("USCF", RatingSystem::Uscf, RatingCategory::Unspecified),
            ("DWZ", RatingSystem::Dwz, RatingCategory::Unspecified),
            ("ICCF", RatingSystem::Iccf, RatingCategory::Unspecified),
            ("ECF", RatingSystem::Ecf, RatingCategory::Unspecified),
            ("Rapid", RatingSystem::Generic, RatingCategory::Rapid),
            ("Rating", RatingSystem::Generic, RatingCategory::Unspecified),
        ] {
            let key = format!("{side}{suffix}");
            if let Some(value) = h[&key].as_u64() {
                extra.details_mut().ratings[i].set(
                    RatingKind { system, category },
                    if value == 0 {
                        Fact::Missing
                    } else {
                        Fact::Value(u32::try_from(value).map_err(|_| invalid())?)
                    },
                )?;
            }
        }
    }
    a.additional = Some(Box::new(extra));
    Ok(PlayableRecord {
        game,
        attributes: a,
    })
}
fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let input = PathBuf::from(args.next().ok_or("wire")?);
    let dest = PathBuf::from(args.next().ok_or("destination")?);
    let reader = BufReader::new(File::open(input)?);
    let records = reader.lines().enumerate().map(|(i, row)| {
        let row = row.map_err(|e| Error::Io(e.to_string()))?;
        let v = serde_json::from_str(&row).map_err(|_| invalid())?;
        record(&v, i as u64).map_err(|e| Error::Invalid(format!("fixture record {i}: {e}")))
    });
    println!(
        "records={}",
        codec::logical_writer::create4(&dest, records, &Cancel::default())?
    );
    Ok(())
}
