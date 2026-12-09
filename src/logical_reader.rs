//! Owned portable projection, intentionally separate from hot native scans.
//! An undecodable field or unrepresentable attachment is reported, never
//! silently replaced by guessed text or a fabricated record.
use crate::{
    codec::{self, AnnotatedEvent, Event, IndexRecord, Names},
    metadata_projection::{HeaderView, supplemental_ratings},
};
use chessdb::{
    GameId,
    metadata::{
        AdditionalMetadata, CountUnit, Fact, MetadataView, PlayerSide, ProvenanceSchema,
        RatingKind, SourceProvenance, TextField,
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
static SI3: ProvenanceSchema = ProvenanceSchema::new("forceply.scidvault", "si3-index", 1);
static SI4: ProvenanceSchema = ProvenanceSchema::new("forceply.scidvault", "si4-index", 1);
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Coverage {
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
#[derive(Default)]
pub(crate) struct Scratch {
    decoder: codec::AnnotationScratch,
}
fn name(view: &HeaderView<'_>, field: TextField) -> Result<Option<String>> {
    match view.text(field) {
        Fact::Value(s) => Ok(Some(s.to_owned())),
        Fact::Missing => Ok(None),
        Fact::Undecodable => Err(Error::Unsupported("SCID undecodable header text")),
        _ => Err(Error::Unsupported("SCID header field")),
    }
}
fn attach(
    line: &mut Line,
    comments: &[Option<&[u8]>],
    next: &mut usize,
    coverage: &mut Coverage,
    encoding: codec::TextEncoding,
) -> Result<()> {
    fn one(
        out: &mut Vec<String>,
        comments: &[Option<&[u8]>],
        next: &mut usize,
        coverage: &mut Coverage,
        encoding: codec::TextEncoding,
    ) -> Result<()> {
        let raw = comments
            .get(*next)
            .ok_or_else(|| corrupt("annotation target"))?;
        *next += 1;
        if let Some(raw) = raw
            && !raw.is_empty()
        {
            out.push(string(raw, encoding)?);
            coverage.text += 1;
        }
        Ok(())
    }
    one(
        &mut line.initial_comments,
        comments,
        next,
        coverage,
        encoding,
    )?;
    for node in &mut line.moves {
        one(
            &mut node.annotation.after,
            comments,
            next,
            coverage,
            encoding,
        )?;
        for alt in &mut node.alternatives {
            attach(alt, comments, next, coverage, encoding)?;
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
    cancel.check()?;
    let view = HeaderView::new(h, names);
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
    // Recognized supplemental text has one canonical authority. Raw values
    // remain bytes until the physical inventory has been validated.
    let mut authored_text: [Option<Vec<u8>>; 2] = [None, None];
    let mut lines = vec![Line::default()];
    let mut comments = Vec::<Option<&[u8]>>::new();
    let mut coverage = Coverage::default();
    let mut start = None;
    let mut failure = None;
    let mut initial = true;
    let mut initials = Vec::new();
    codec::scan_annotated_cancelable(
        body,
        &mut scratch.decoder,
        Some(&|| cancel.check().is_err()),
        |item| {
            if failure.is_some() {
                return;
            }
            let result = (|| -> Result<()> {
                cancel.check()?;
                match item {
                    AnnotatedEvent::Physical { target, event } => {
                        match event {
                            Event::Tag { code, name, value } => {
                                let key = match name {
                                    Some(n) => string(n, names.encoding())?,
                                    None => TAGS
                                        .get(usize::from(code.saturating_sub(241)))
                                        .ok_or(Error::Unsupported("unknown native SCID tag code"))?
                                        .to_string(),
                                };
                                let slot = if key.eq_ignore_ascii_case("Annotator") {
                                    Some(0)
                                } else if key.eq_ignore_ascii_case("Source") {
                                    Some(1)
                                } else {
                                    None
                                };
                                if let Some(i) = slot {
                                    if authored_text[i].replace(value.to_vec()).is_some() {
                                        return Err(corrupt("duplicate canonical SCID text tag"));
                                    }
                                    return Ok(());
                                }
                                // A FEN/SetUp tag is redundant with the native start,
                                // but retain it as source evidence only if consistent.
                                if key.eq_ignore_ascii_case("FEN")
                                    || key.eq_ignore_ascii_case("SetUp")
                                {
                                    let text = string(value, names.encoding())?;
                                    if header.tags.insert(key, text).is_some() {
                                        return Err(corrupt("duplicate SCID tag"));
                                    }
                                } else if header
                                    .tags
                                    .insert(key, string(value, names.encoding())?)
                                    .is_some()
                                {
                                    return Err(corrupt("duplicate SCID tag"));
                                }
                            }
                            Event::Start { flags, board } => {
                                start = Some(
                                    if flags & 1 == 0 && *board == gigachess::Board::startpos() {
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
                                comments.push(None);
                                initial = true;
                            }
                            Event::Move { word, .. } => {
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
                                if target.0 as usize != comments.len() {
                                    return Err(corrupt("SCID ordinal"));
                                }
                                comments.push(None);
                                initial = false;
                            }
                            Event::VariationStart { .. } => {
                                if lines.len() > 128 {
                                    return Err(Error::ResourceLimit);
                                }
                                initials.push(initial);
                                lines.push(Line::default());
                                comments.push(None);
                                initial = true;
                            }
                            Event::VariationEnd { .. } => {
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
                            Event::Nag(n) => {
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
                    AnnotatedEvent::Comment { target, bytes } => {
                        let slot = comments
                            .get_mut(target.0 as usize)
                            .ok_or_else(|| corrupt("SCID comment target"))?;
                        if slot.replace(bytes).is_some() {
                            return Err(corrupt("multiple SCID comments"));
                        }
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
    let mut next = 0;
    attach(
        &mut line,
        &comments,
        &mut next,
        &mut coverage,
        names.encoding(),
    )?;
    if next != comments.len() {
        return Err(corrupt("SCID annotation inventory"));
    }
    normalize(&mut line);
    header.mainline_plies = u32::try_from(line.moves.len()).map_err(|_| Error::ResourceLimit)?;
    let start = start.ok_or_else(|| corrupt("SCID start"))?;
    // Preserve original extra tags as tags, not guessed supplemental types.
    // Start tags must not contradict the authoritative Board96.
    if let Some(fen) = header.tags.remove("FEN") {
        let b = gigachess::fen::parse_fen(&fen).map_err(|_| corrupt("SCID FEN tag"))?;
        if b != start.board()? {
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
    let (white, black) = h.rating_words();
    extra.details_mut().ratings = [supplemental_ratings(white)?, supplemental_ratings(black)?];
    attributes.provenance = Some(
        SourceProvenance::from_static(
            if h.bytes().len() == 47 { &SI4 } else { &SI3 },
            Some(id),
            h.bytes(),
        )?
        .with_origin(snapshot),
    );
    if names.encoding() != codec::TextEncoding::Utf8 {
        static ENCODING: ProvenanceSchema =
            ProvenanceSchema::new("forceply.scidvault", "text-encoding", 1);
        extra.details_mut().provenance.push(
            SourceProvenance::from_static(
                &ENCODING,
                Some(id),
                names.encoding().label().as_bytes(),
            )?
            .with_origin(snapshot),
        );
    }
    for (i, raw) in authored_text.into_iter().enumerate() {
        let Some(raw) = raw else { continue };
        let field = [TextField::Annotator, TextField::Source][i];
        let dest = if i == 0 {
            &mut attributes.annotator
        } else {
            &mut attributes.source
        };
        match names.encoding().decode(&raw) {
            Some(text) => *dest = (!text.is_empty()).then(|| text.into_owned()),
            None => {
                // Unknown is not absent. Retain the undecodable wire bytes
                // as explicitly scoped source evidence.
                static ANNOTATOR: ProvenanceSchema =
                    ProvenanceSchema::new("forceply.scidvault", "annotator-tag", 1);
                static SOURCE: ProvenanceSchema =
                    ProvenanceSchema::new("forceply.scidvault", "source-tag", 1);
                extra.details_mut().undecodable_text.push(field);
                extra.details_mut().provenance.push(
                    SourceProvenance::from_static(
                        if i == 0 { &ANNOTATOR } else { &SOURCE },
                        Some(id),
                        &raw,
                    )?
                    .with_origin(snapshot),
                );
            }
        }
    }
    attributes.additional = Some(Box::new(extra));
    attributes.validate_playable(&game)?;
    cancel.check()?;
    Ok((PlayableRecord { game, attributes }, coverage))
}
