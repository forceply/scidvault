//! Shared normalized mainline corpus projection. No native-format metadata
//! or source slot numbers enter canonical game identity.
use super::*;
use gigachess::{Board, Move};

/// Normalized one-based record identity; adapters must preserve its mapping.
/// Tags intentionally exclude format-private metadata; annotations are empty.
pub fn mainline_game(header: Header, start: Start, words: &[MoveWord]) -> Result<Game> {
    if words.len() != header.mainline_plies as usize {
        return Err(Error::Invalid("mainline ply count".into()));
    }
    Ok(Game {
        header,
        start,
        line: Line {
            initial_comments: vec![],
            moves: words
                .iter()
                .map(|&word| Node {
                    word,
                    annotation: Annotation {
                        before: vec![],
                        after: vec![],
                        nags: vec![],
                    },
                    alternatives: vec![],
                })
                .collect(),
        },
    })
}

/// Validate without allocating hit vectors. For import/verification, not a
/// replacement for the independent slow search oracle.
pub fn validate_game(game: &Game, cancel: &Cancel) -> Result<()> {
    fn line(mut board: Board, l: &Line, c: &Cancel, depth: usize) -> Result<()> {
        if depth > 128 {
            return Err(Error::Invalid("variation nesting exceeds 128".into()));
        }
        for n in &l.moves {
            c.check()?;
            for alt in &n.alternatives {
                if alt.moves.is_empty() {
                    return Err(Error::Invalid("empty alternative".into()));
                }
                line(board, alt, c, depth + 1)?;
            }
            let m = Move::from_word(n.word);
            // The pinned GigaChess checked transition rejects noncanonical
            // packed words and illegal moves. Exhaustive packed-word parity
            // tests retain the former legal-list check as an independent
            // oracle. Do not generate a full move list just to check one move.
            board.play(m).map_err(|_| {
                if m == Move::NULL {
                    Error::Corrupt("illegal move".into())
                } else {
                    Error::Corrupt(format!(
                        "noncanonical or illegal moves2 word {:04x}",
                        n.word
                    ))
                }
            })?;
        }
        Ok(())
    }
    cancel.check()?;
    let h = &game.header;
    if h.mainline_plies as usize != game.line.moves.len() {
        return Err(Error::Corrupt("header ply count mismatch".into()));
    }
    let d = &h.date;
    if matches!(
        crate::metadata::date_fact(d.year_opt(), d.month, d.day),
        crate::metadata::Fact::Undecodable
    ) {
        return Err(Error::Invalid("invalid partial date".into()));
    }
    if h.white_elo == Fact::Value(0) || h.black_elo == Fact::Value(0) {
        return Err(Error::Invalid(
            "zero rating represents unknown, use Fact::Missing".into(),
        ));
    }
    line(game.start.board()?, &game.line, cancel, 0)?;
    cancel.check()
}
