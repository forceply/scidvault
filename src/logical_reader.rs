//! Owned portable projection, intentionally separate from hot native scans.
//! An undecodable field or unrepresentable attachment is reported, never
//! silently replaced by guessed text or a fabricated record.
use crate::{
    codec::{self, IndexRecord, Names},
    metadata_projection::{HeaderView, HeaderView5, NameFacts, NativeHeaderView, RowFacts},
};
use chessdb::{
    GameId,
    metadata::{
        AdditionalMetadata, CountUnit, Fact, MetadataView, PlayerSide, ProvenanceSchema,
        RatingCategory, RatingKind, RatingSystem, SourceProvenance, TextField,
    },
    query::Snapshot,
    read::{CoverageSummary, ProjectionCoverage},
    record::{
        Annotation, Cancel, Entity, Error, Game, Header, Line, Node, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
use std::collections::BTreeMap;
type Result<T> = std::result::Result<T, Error>;
const TAGS: [&str; 10] = [
    "WhiteCountry",
    "BlackCountry",
    "Annotator",
    "PlyCount",
    "EventDate",
    "Opening",
    "Variation",
    "Setup",
    "Source",
    "SetUp",
];
fn corrupt(s: &str) -> Error {
    Error::Corrupt(s.into())
}
fn decode(e: codec::Error) -> Error {
    match e {
        codec::Error::ResourceLimit => Error::ResourceLimit,
        codec::Error::Cancelled => Error::Cancelled,
        codec::Error::UnsupportedVariant => Error::Unsupported("SCID variant"),
        _ => corrupt(&e.to_string()),
    }
}
fn string(raw: &[u8], encoding: codec::TextEncoding) -> Result<String> {
    encoding
        .decode(raw)
        .map(|s| s.into_owned())
        .ok_or(Error::Unsupported("SCID legacy text encoding"))
}
/// Native SCID annotation projection receipt for owned logical record reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    text: u64,
    symbols: u64,
}
impl ProjectionCoverage for Coverage {
    fn summary(&self) -> CoverageSummary {
        CoverageSummary::NativeSource {
            observed: self.text + self.symbols,
            text: self.text,
            symbols: self.symbols,
            omitted: 0,
            unresolved_attachments: 0,
            relocated_text: 0,
            language_labels_omitted: 0,
            symbol_roles_omitted: 0,
            decoding_fallback: 0,
            metadata_incomplete: false,
        }
    }
}
const EXTRA_RATINGS: [RatingKind; 6] = [
    RatingKind {
        system: RatingSystem::Generic,
        category: RatingCategory::Unspecified,
    },
    RatingKind {
        system: RatingSystem::Generic,
        category: RatingCategory::Rapid,
    },
    RatingKind {
        system: RatingSystem::Iccf,
        category: RatingCategory::Unspecified,
    },
    RatingKind {
        system: RatingSystem::Uscf,
        category: RatingCategory::Unspecified,
    },
    RatingKind {
        system: RatingSystem::Dwz,
        category: RatingCategory::Unspecified,
    },
    RatingKind {
        system: RatingSystem::Ecf,
        category: RatingCategory::Unspecified,
    },
];
#[derive(Default)]
pub(crate) struct Scratch {
    decoder: codec::AnnotationScratch,
    comments: Vec<CommentSpan>,
    initials: Vec<bool>,
    lines: Vec<Line>,
}
#[derive(Clone, Copy)]
struct CommentSpan {
    target: u32,
    start: usize,
    len: usize,
}
fn name(view: &impl MetadataView, field: TextField) -> Result<Option<String>> {
    match view.text(field) {
        Fact::Value(s) => Ok(Some(s.to_owned())),
        Fact::Missing => Ok(None),
        Fact::Undecodable => Err(Error::Unsupported("SCID undecodable header text")),
        _ => Err(Error::Unsupported("SCID header field")),
    }
}

fn attach(
    line: &mut Line,
    body: &[u8],
    comments: &mut std::iter::Peekable<std::slice::Iter<'_, CommentSpan>>,
    next: &mut u32,
    coverage: &mut Coverage,
    encoding: codec::TextEncoding,
) -> Result<()> {
    fn one(
        out: &mut Vec<String>,
        body: &[u8],
        comments: &mut std::iter::Peekable<std::slice::Iter<'_, CommentSpan>>,
        next: &mut u32,
        coverage: &mut Coverage,
        encoding: codec::TextEncoding,
    ) -> Result<()> {
        let target = *next;
        *next = next.checked_add(1).ok_or(Error::ResourceLimit)?;
        if let Some(span) = comments.peek() {
            if span.target < target {
                return Err(corrupt("annotation target order"));
            }
            if span.target == target {
                let span = comments.next().unwrap();
                let end = span
                    .start
                    .checked_add(span.len)
                    .ok_or(Error::ResourceLimit)?;
                let raw = body
                    .get(span.start..end)
                    .ok_or_else(|| corrupt("annotation span"))?;
                if !raw.is_empty() {
                    out.push(string(raw, encoding)?);
                    coverage.text += 1;
                }
            }
        }
        Ok(())
    }
    one(
        &mut line.initial_comments,
        body,
        comments,
        next,
        coverage,
        encoding,
    )?;
    for node in &mut line.moves {
        one(
            &mut node.annotation.after,
            body,
            comments,
            next,
            coverage,
            encoding,
        )?;
        for alt in &mut node.alternatives {
            attach(alt, body, comments, next, coverage, encoding)?;
        }
    }
    Ok(())
}
// A physical alternative of the first move of an existing variation is
// logically another sibling at the same parent anchor. Match TreeCursor
// and ChessDB's canonical branch path convention.
fn normalize(line: &mut Line) {
    for node in &mut line.moves {
        for alt in &mut node.alternatives {
            normalize(alt);
        }
        let needs = node
            .alternatives
            .iter()
            .any(|a| a.moves.first().is_some_and(|n| !n.alternatives.is_empty()));
        if needs {
            let mut out = Vec::with_capacity(node.alternatives.len());
            for mut alt in std::mem::take(&mut node.alternatives) {
                let siblings = alt
                    .moves
                    .first_mut()
                    .map(|n| std::mem::take(&mut n.alternatives))
                    .unwrap_or_default();
                out.push(alt);
                out.extend(siblings);
            }
            node.alternatives = out;
        }
    }
}
pub(crate) fn project(
    id: GameId,
    snapshot: Snapshot,
    h: IndexRecord<'_>,
    names: &Names,
    body: &[u8],
    scratch: &mut Scratch,
    cancel: &Cancel,
) -> Result<(PlayableRecord, Coverage)> {
    project_native::<false, _, _>(
        id,
        snapshot,
        HeaderView::new(h, names),
        names.encoding(),
        false,
        body,
        scratch,
        cancel,
    )
}
/// Reuse the same owned tree and metadata projector on SI5 native facts.
/// The common-contract release gate still applies to external activation.
#[allow(clippy::too_many_arguments)]
pub(crate) fn project5(
    id: GameId,
    snapshot: Snapshot,
    h: codec::si5::RowView<'_>,
    names: [&[u8]; 5],
    encoding: codec::TextEncoding,
    body: &[u8],
    scratch: &mut Scratch,
    cancel: &Cancel,
) -> Result<(PlayableRecord, Coverage)> {
    project_native::<true, _, _>(
        id,
        snapshot,
        HeaderView5::new5(h, names.map(Some), encoding),
        encoding,
        h.chess960(),
        body,
        scratch,
        cancel,
    )
}
#[allow(clippy::too_many_arguments)]
fn project_native<const SI5: bool, R: RowFacts, N: NameFacts>(
    id: GameId,
    snapshot: Snapshot,
    view: NativeHeaderView<R, N>,
    encoding: codec::TextEncoding,
    chess960: bool,
    body: &[u8],
    scratch: &mut Scratch,
    cancel: &Cancel,
) -> Result<(PlayableRecord, Coverage)> {
    cancel.check()?;
    let h = view.row();
    let entity = |field| {
        Ok::<_, Error>(Entity {
            id: None,
            name: name(&view, field)?,
        })
    };
    let date = match view.date() {
        Fact::Value(d) => d,
        Fact::Missing => Default::default(),
        _ => return Err(corrupt("SCID date")),
    };
    let score = view.score();
    if matches!(score, Fact::Undecodable) {
        return Err(corrupt("SCID score"));
    }
    let eco = name(&view, TextField::Eco)?;
    let mut header = Header {
        id,
        white: entity(TextField::White)?,
        black: entity(TextField::Black)?,
        event: entity(TextField::Event)?,
        site: entity(TextField::Site)?,
        date,
        white_elo: view.rating(PlayerSide::White, RatingKind::ELO),
        black_elo: view.rating(PlayerSide::Black, RatingKind::ELO),
        result: score,
        eco,
        round: name(&view, TextField::Round)?,
        tags: BTreeMap::new(),
        mainline_plies: 0,
    };
    scratch.lines.clear();
    scratch.lines.push(Line::default());
    let lines = &mut scratch.lines;
    // The native modulo count is a bounded allocation hint, never an
    // authority for traversal or output. Actual length comes from decoding.
    let hint = usize::from(h.reported_plies()).min(body.len());
    // The legacy count is modulo 1024. It is a capacity hint only;
    // cap the up-front reserve, preserving fallible growth thereafter.
    let hint = if SI5 { hint } else { hint.min(1023) };
    lines[0]
        .moves
        .try_reserve_exact(hint)
        .map_err(|_| Error::ResourceLimit)?;
    scratch.comments.clear();
    scratch.initials.clear();
    let comments = &mut scratch.comments;
    let initials = &mut scratch.initials;
    let mut targets = 0u32;
    let mut coverage = Coverage::default();
    let mut start = None;
    let mut failure = None;
    let mut initial = true;
    let mut has_variations = false;
    codec::scan_owned_projection::<SI5>(
        body,
        &mut scratch.decoder,
        chess960,
        Some(&|| cancel.check().is_err()),
        |item| {
            if failure.is_some() {
                return;
            }
            let result = (|| -> Result<()> {
                match item {
                    codec::AnnotatedProjection::Physical { target, event } => {
                        match event {
                            codec::ProjectionEvent::Tag { code, name, value } => {
                                let key = match name {
                                    Some(n) => string(n, encoding)?,
                                    None => TAGS
                                        .get(usize::from(code.saturating_sub(241)))
                                        .ok_or(Error::Unsupported("unknown native SCID tag code"))?
                                        .to_string(),
                                };
                                // A FEN/SetUp tag is redundant with the native start,
                                // but retain it as source evidence only if consistent.
                                if key.eq_ignore_ascii_case("FEN")
                                    || key.eq_ignore_ascii_case("SetUp")
                                {
                                    let text = string(value, encoding)?;
                                    if header.tags.insert(key, text).is_some() {
                                        return Err(corrupt("duplicate SCID tag"));
                                    }
                                } else if header
                                    .tags
                                    .insert(key, string(value, encoding)?)
                                    .is_some()
                                {
                                    return Err(corrupt("duplicate SCID tag"));
                                }
                            }
                            codec::ProjectionEvent::Start { flags, board } => {
                                start = Some(
                                    if flags & 1 == 0
                                        && (!header
                                            .tags
                                            .keys()
                                            .any(|k| k.eq_ignore_ascii_case("FEN"))
                                            || *board == gigachess::Board::startpos())
                                    {
                                        Start::Standard
                                    } else {
                                        Start::Board96(
                                            board
                                                .to_board96()
                                                .map_err(|_| corrupt("Board96 start"))?
                                                .to_vec(),
                                        )
                                    },
                                );
                                if target.0 != targets {
                                    return Err(corrupt("SCID ordinal"));
                                }
                                targets = targets.checked_add(1).ok_or(Error::ResourceLimit)?;
                                initial = true;
                            }
                            codec::ProjectionEvent::Move { word, .. } => {
                                let l = lines.last_mut().ok_or_else(|| corrupt("SCID line"))?;
                                l.moves.try_reserve(1).map_err(|_| Error::ResourceLimit)?;
                                l.moves.push(Node {
                                    word: word.word(),
                                    annotation: Annotation {
                                        before: vec![],
                                        after: vec![],
                                        nags: vec![],
                                    },
                                    alternatives: vec![],
                                });
                                if target.0 != targets {
                                    return Err(corrupt("SCID ordinal"));
                                }
                                targets = targets.checked_add(1).ok_or(Error::ResourceLimit)?;
                                initial = false;
                            }
                            codec::ProjectionEvent::VariationStart { .. } => {
                                if lines.len() > 128 {
                                    return Err(Error::ResourceLimit);
                                }
                                has_variations = true;
                                initials.push(initial);
                                lines.push(Line::default());
                                if target.0 != targets {
                                    return Err(corrupt("SCID ordinal"));
                                }
                                targets = targets.checked_add(1).ok_or(Error::ResourceLimit)?;
                                initial = true;
                            }
                            codec::ProjectionEvent::VariationEnd { .. } => {
                                let alt = lines.pop().ok_or_else(|| corrupt("SCID branch"))?;
                                if alt.moves.is_empty() {
                                    return Err(Error::Unsupported("empty SCID variation"));
                                }
                                let node = lines
                                    .last_mut()
                                    .and_then(|l| l.moves.last_mut())
                                    .ok_or_else(|| corrupt("SCID branch anchor"))?;
                                node.alternatives.push(alt);
                                initial =
                                    initials.pop().ok_or_else(|| corrupt("SCID branch stack"))?;
                            }
                            codec::ProjectionEvent::Nag(n) => {
                                if n == 0 {
                                    return Err(corrupt("zero SCID NAG"));
                                }
                                if initial {
                                    return Err(Error::Unsupported(
                                        "initial-position NAG in owned logical record",
                                    ));
                                }
                                lines
                                    .last_mut()
                                    .and_then(|l| l.moves.last_mut())
                                    .ok_or_else(|| corrupt("SCID NAG target"))?
                                    .annotation
                                    .nags
                                    .push(u16::from(n));
                                coverage.symbols += 1;
                            }
                            _ => {}
                        }
                    }
                    codec::AnnotatedProjection::Comment { target, bytes } => {
                        if target.0 >= targets
                            || comments.last().is_some_and(|s| s.target >= target.0)
                        {
                            return Err(corrupt("SCID comment target"));
                        }
                        let start = bytes
                            .as_ptr()
                            .addr()
                            .checked_sub(body.as_ptr().addr())
                            .filter(|&start| {
                                start <= body.len() && bytes.len() <= body.len() - start
                            })
                            .ok_or_else(|| corrupt("SCID comment span"))?;
                        comments.try_reserve(1).map_err(|_| Error::ResourceLimit)?;
                        comments.push(CommentSpan {
                            target: target.0,
                            start,
                            len: bytes.len(),
                        });
                    }
                }
                Ok(())
            })();
            if let Err(e) = result {
                failure = Some(e);
            }
        },
    )
    .map_err(decode)?;
    if let Some(e) = failure {
        return Err(e);
    }
    if lines.len() != 1 {
        return Err(corrupt("SCID branch stack"));
    }
    let mut line = lines.pop().unwrap();
    if !comments.is_empty() {
        let mut next = 0;
        let mut spans = comments.iter().peekable();
        attach(
            &mut line,
            body,
            &mut spans,
            &mut next,
            &mut coverage,
            encoding,
        )?;
        if next != targets || spans.next().is_some() {
            return Err(corrupt("SCID annotation inventory"));
        }
    }
    if has_variations {
        normalize(&mut line);
    }
    header.mainline_plies = u32::try_from(line.moves.len()).map_err(|_| Error::ResourceLimit)?;
    let start = start.ok_or_else(|| corrupt("SCID start"))?;
    // Preserve original extra tags as tags, not guessed supplemental types.
    // Start tags must not contradict the authoritative Board96.
    if !header.tags.is_empty() {
        if let Some(fen) = header.tags.remove("FEN") {
            let expected = start.board()?;
            let b = if SI5 {
                gigachess::fen::parse_fen_with_variant(
                    &fen,
                    if expected.is_chess960() {
                        gigachess::Variant::Chess960
                    } else {
                        gigachess::Variant::Standard
                    },
                )
            } else {
                gigachess::fen::parse_fen(&fen)
            }
            .map_err(|_| corrupt("SCID FEN tag"))?;
            if b != expected {
                return Err(corrupt("conflicting SCID FEN tag"));
            }
        }
        for key in ["SetUp", "Setup"] {
            if let Some(v) = header.tags.remove(key)
                && (v != "1" || matches!(start, Start::Standard))
            {
                return Err(corrupt("conflicting SCID setup tag"));
            }
        }
    }
    let game = Game {
        header,
        start,
        line,
    };
    let mut attributes = RecordAttributes::authored(&game)?;
    attributes.eco = view.eco_code();
    let mut extra = AdditionalMetadata {
        event_date: view.event_date(),
        counts: [view.reported_count(CountUnit::Plies), Fact::Unsupported],
        ..Default::default()
    };
    // Preserve supported missing and undecodable facts, not just values.
    {
        let details = extra.details_mut();
        for (slot, side) in [PlayerSide::White, PlayerSide::Black]
            .into_iter()
            .enumerate()
        {
            for kind in EXTRA_RATINGS {
                details.ratings[slot].set(kind, view.rating(side, kind))?;
            }
        }
        if encoding != codec::TextEncoding::Utf8 {
            static ENCODING: ProvenanceSchema =
                ProvenanceSchema::new("forceply.scidvault", "text-encoding", 1);
            details.provenance.push(
                SourceProvenance::from_static(&ENCODING, Some(id), encoding.label().as_bytes())?
                    .with_origin(snapshot),
            );
        }
    }
    attributes.provenance = Some(
        SourceProvenance::from_static(view.schema(), Some(id), h.raw())?.with_origin(snapshot),
    );
    attributes.additional = Some(Box::new(extra));
    attributes.validate_playable(&game)?;
    cancel.check()?;
    Ok((PlayableRecord { game, attributes }, coverage))
}
