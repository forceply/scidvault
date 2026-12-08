//! Shared annotation predicates over the original SCID comment/NAG inventory.
//! SCID stores comment strings after the moves. Reusable target/path buffers
//! resolve those delayed strings without allocating an owned game or text.
use crate::{
    codec::{self, AnnotatedEvent, Event},
    tree::TreeCursor,
};
use chessdb::{
    annotation::{AnnotationRef, Attachment, Criterion, Kind, Placement, Scope, Value},
    query::{Cancellation, QueryError, Result, Truth},
};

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
#[derive(Clone, Copy, Default)]
struct Target {
    path_start: usize,
    path_len: usize,
    ply: u32,
    initial: bool,
}
impl Target {
    fn attachment(self, paths: &[u32]) -> Attachment<'_> {
        let path = &paths[self.path_start..self.path_start + self.path_len];
        if self.initial {
            Attachment::Initial { path }
        } else {
            Attachment::Move {
                path,
                ply: self.ply,
                placement: Placement::After,
            }
        }
    }
}
#[derive(Default)]
pub(crate) struct Scratch {
    decoder: codec::AnnotationScratch,
    tree: TreeCursor,
    targets: Vec<Target>,
    paths: Vec<u32>,
    // A path is copied only when entering a physical variation, not per move.
    path_stack: Vec<(usize, usize)>,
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
        self.tree.reset();
        self.targets.clear();
        self.paths.clear();
        self.path_stack.clear();
        scans.clear();
        results.clear();
        scans
            .try_reserve(predicates.len())
            .map_err(|_| QueryError::ResourceLimit)?;
        results
            .try_reserve(predicates.len())
            .map_err(|_| QueryError::ResourceLimit)?;
        scans.extend(predicates.iter().map(|p| p.scan()));
        let mut path = (0usize, 0usize);
        let mut failure = None;
        let decoded = codec::scan_annotated_cancelable(
            body,
            &mut self.decoder,
            cancel.0.map(|f| f as &dyn Fn() -> bool),
            |item| {
                if failure.is_some() {
                    return;
                }
                let outcome = (|| -> Result<()> {
                    cancel.check()?;
                    match item {
                        AnnotatedEvent::Physical { target, event } => {
                            let initial = match event {
                                Event::Start { .. } => Some(true),
                                Event::Move { ply, .. } => {
                                    self.tree.played(ply)?;
                                    Some(false)
                                }
                                Event::VariationStart { ply, .. } => {
                                    self.tree.enter(ply)?;
                                    self.path_stack
                                        .try_reserve(1)
                                        .map_err(|_| QueryError::ResourceLimit)?;
                                    self.path_stack.push(path);
                                    let p = self.tree.path();
                                    self.paths
                                        .try_reserve(p.len())
                                        .map_err(|_| QueryError::ResourceLimit)?;
                                    path = (self.paths.len(), p.len());
                                    self.paths.extend_from_slice(p);
                                    Some(true)
                                }
                                Event::VariationEnd { ply, .. } => {
                                    self.tree.leave(ply)?;
                                    path = self
                                        .path_stack
                                        .pop()
                                        .ok_or(QueryError::Undecodable("annotation branch"))?;
                                    None
                                }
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
                                            t.attachment(&self.paths),
                                            Value::Symbol(u16::from(n)),
                                        )?;
                                    }
                                    None
                                }
                                _ => None,
                            };
                            if let Some(initial) = initial {
                                if self.targets.len() != target.0 as usize {
                                    return Err(QueryError::Undecodable("annotation ordinal"));
                                }
                                self.targets
                                    .try_reserve(1)
                                    .map_err(|_| QueryError::ResourceLimit)?;
                                self.targets.push(Target {
                                    path_start: path.0,
                                    path_len: path.1,
                                    ply: self.tree.ply(),
                                    initial,
                                });
                            }
                        }
                        AnnotatedEvent::Comment { target, bytes } => {
                            let t = self
                                .targets
                                .get(target.0 as usize)
                                .ok_or(QueryError::Undecodable("comment target"))?;
                            if !bytes.is_empty() {
                                let decoded = encoding.decode(bytes);
                                let value = decoded
                                    .as_deref()
                                    .map_or(Value::Kind(Kind::Text), Value::Text);
                                observe(
                                    scans,
                                    &mut self.text,
                                    cancel,
                                    t.attachment(&self.paths),
                                    value,
                                )?;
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

use chessdb_exec::annotation::{Compiled, Scan};
