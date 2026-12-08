//! Shared annotation predicates over the original SCID comment/NAG inventory.
//! SCID stores comment strings after moves. Membership only needs an
//! attachment category, not a portable witness path or ply. The shared
//! matcher remains authoritative; never expose these scope-only attachments.
use crate::codec::{self, AnnotatedEvent, Event};
use chessdb::{
    annotation::{AnnotationRef, Attachment, Criterion, Kind, Placement, Scope, Value},
    query::{Cancellation, QueryError, Result, Truth},
};
use chessdb_exec::annotation::{Compiled, Scan};

pub(crate) fn supports(p: &chessdb::annotation::Predicate) -> bool {
    matches!(
        p.scope,
        Scope::Any | Scope::Initial | Scope::MainlineMove | Scope::VariationMove
    ) && matches!(
        p.criterion,
        Criterion::Any
            | Criterion::Kind(Kind::Text | Kind::Symbol)
            | Criterion::Text { .. }
            | Criterion::WholeWord(_)
            | Criterion::Symbol(_)
    )
}
#[derive(Clone, Copy)]
#[repr(u8)]
enum Target {
    Initial,
    Mainline,
    Variation,
}
impl Target {
    // Internal membership-only adapter to the pinned shared matcher.
    // Scan observes only initial vs move and empty vs nonempty path.
    // These values must NEVER be returned as occurrence locations.
    fn attachment(self) -> Attachment<'static> {
        match self {
            Self::Initial => Attachment::Initial { path: &[] },
            Self::Mainline => Attachment::Move {
                path: &[],
                ply: 0,
                placement: Placement::After,
            },
            Self::Variation => Attachment::Move {
                path: &[0, 0],
                ply: 0,
                placement: Placement::After,
            },
        }
    }
}
#[derive(Default)]
pub(crate) struct Scratch {
    decoder: codec::AnnotationScratch,
    targets: Vec<Target>,
    text: String,
}
impl Scratch {
    pub fn scan<'p>(
        &mut self,
        body: &[u8],
        encoding: codec::TextEncoding,
        predicates: &[&'p Compiled],
        scans: &mut Vec<Scan<'p>>,
        results: &mut Vec<Result<Truth>>,
        cancel: Cancellation<'_>,
    ) -> Result<()> {
        self.scan_with_physical(body, encoding, predicates, scans, results, cancel, |_| {})
    }
    /// Forward borrowed physical events during the same validated annotation
    /// scan. The consumer's provisional state must be discarded on failure.
    #[allow(clippy::too_many_arguments)]
    pub fn scan_with_physical<'p>(
        &mut self,
        body: &[u8],
        encoding: codec::TextEncoding,
        predicates: &[&'p Compiled],
        scans: &mut Vec<Scan<'p>>,
        results: &mut Vec<Result<Truth>>,
        cancel: Cancellation<'_>,
        physical: impl for<'a, 'b> FnMut(&Event<'a, 'b>),
    ) -> Result<()> {
        self.scan_variant_with_physical::<false>(
            body, encoding, false, predicates, scans, results, cancel, physical,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn scan_variant_with_physical<'p, const SI5: bool>(
        &mut self,
        body: &[u8],
        encoding: codec::TextEncoding,
        chess960: bool,
        predicates: &[&'p Compiled],
        scans: &mut Vec<Scan<'p>>,
        results: &mut Vec<Result<Truth>>,
        cancel: Cancellation<'_>,
        mut physical: impl for<'a, 'b> FnMut(&Event<'a, 'b>),
    ) -> Result<()> {
        self.targets.clear();
        scans.clear();
        results.clear();
        scans
            .try_reserve(predicates.len())
            .map_err(|_| QueryError::ResourceLimit)?;
        results
            .try_reserve(predicates.len())
            .map_err(|_| QueryError::ResourceLimit)?;
        scans.extend(predicates.iter().map(|p| p.scan()));
        let needs_text = predicates.iter().any(|p| p.demand().text);
        let mut failure = None;
        let decoded = codec::scan_annotated_variant_cancelable::<SI5>(
            body,
            &mut self.decoder,
            chess960,
            cancel.0.map(|f| f as &dyn Fn() -> bool),
            |item| {
                if failure.is_some() {
                    return;
                }
                let outcome = (|| -> Result<()> {
                    cancel.check()?;
                    match item {
                        AnnotatedEvent::Physical { target, event } => {
                            physical(&event);
                            let scope = match event {
                                Event::Start { .. } | Event::VariationStart { .. } => {
                                    Some(Target::Initial)
                                }
                                Event::Move { depth, .. } => Some(if depth == 0 {
                                    Target::Mainline
                                } else {
                                    Target::Variation
                                }),
                                Event::Nag(n) => {
                                    let t = self
                                        .targets
                                        .get(target.0 as usize)
                                        .ok_or(QueryError::Undecodable("annotation target"))?;
                                    if n != 0 {
                                        observe(
                                            scans,
                                            &mut self.text,
                                            cancel,
                                            t.attachment(),
                                            Value::Symbol(u16::from(n)),
                                        )?;
                                    }
                                    None
                                }
                                _ => None,
                            };
                            if let Some(scope) = scope {
                                if self.targets.len() != target.0 as usize {
                                    return Err(QueryError::Undecodable("annotation ordinal"));
                                }
                                self.targets
                                    .try_reserve(1)
                                    .map_err(|_| QueryError::ResourceLimit)?;
                                self.targets.push(scope);
                            }
                        }
                        AnnotatedEvent::Comment { target, bytes } => {
                            let t = self
                                .targets
                                .get(target.0 as usize)
                                .ok_or(QueryError::Undecodable("comment target"))?;
                            if !bytes.is_empty() {
                                let decoded = if needs_text {
                                    encoding.decode(bytes)
                                } else {
                                    None
                                };
                                let value = decoded
                                    .as_deref()
                                    .map_or(Value::Kind(Kind::Text), Value::Text);
                                observe(scans, &mut self.text, cancel, t.attachment(), value)?;
                            }
                        }
                    }
                    Ok(())
                })();
                if let Err(e) = outcome {
                    failure = Some(e);
                }
            },
        );
        cancel.check()?;
        if let Some(e) = failure {
            return Err(e);
        }
        decoded.map_err(|e| match e {
            codec::Error::ResourceLimit => QueryError::ResourceLimit,
            codec::Error::Cancelled => QueryError::Cancelled,
            codec::Error::UnsupportedVariant => QueryError::Unsupported("SCID variant"),
            _ => QueryError::Undecodable("SCID annotation inventory"),
        })?;
        results.extend(scans.drain(..).map(|s| Ok(s.finish(true))));
        Ok(())
    }
}

fn observe(
    scans: &mut [Scan<'_>],
    text: &mut String,
    cancel: Cancellation<'_>,
    attachment: Attachment<'_>,
    value: Value<'_>,
) -> Result<()> {
    for scan in scans {
        if !scan.matched() {
            scan.observe(AnnotationRef::new(attachment, value, None), text, cancel)?;
        }
    }
    Ok(())
}
