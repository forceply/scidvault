//! Optional compiled annotation evaluation.
use chessdb::annotation::*;
use chessdb::query::{Cancellation, QueryError, Result, Truth};
use chessdb::text::{Needle, TextMatch, fold_into};
/// Compiled once per query; borrowed visitor items need not be materialized.
#[derive(Clone, Debug)]
pub struct Compiled {
    predicate: Predicate,
    needle: Option<Needle>,
}
impl Compiled {
    pub fn new(predicate: &Predicate) -> Result<Self> {
        predicate.validate()?;
        let needle = match &predicate.criterion {
            Criterion::Text { value, mode } => Needle::new(value, *mode),
            Criterion::WholeWord(value) => Needle::new(value, TextMatch::Contains),
            Criterion::Any | Criterion::Kind(_) | Criterion::Symbol(_) => None,
            _ => return Err(QueryError::Unsupported("annotation criterion")),
        };
        Ok(Self {
            predicate: predicate.clone(),
            needle,
        })
    }
    pub fn demand(&self) -> Demand {
        Demand::new(
            matches!(
                self.predicate.criterion,
                Criterion::Text { .. } | Criterion::WholeWord(_)
            ),
            matches!(self.predicate.criterion, Criterion::Symbol(_)),
        )
    }
    pub fn predicate(&self) -> &Predicate {
        &self.predicate
    }
    pub fn scan(&self) -> Scan<'_> {
        Scan {
            compiled: self,
            truth: Truth::No,
        }
    }
}
/// Scan only the requested facts. Finish only after a complete source
/// traversal (or a definitive positive witness); incomplete coverage is
/// Unknown, never a successful absence. Structural decode failures should
/// be returned as typed errors by the backend.
pub struct Scan<'a> {
    compiled: &'a Compiled,
    truth: Truth,
}
impl Scan<'_> {
    pub fn observe(
        &mut self,
        item: AnnotationRef<'_>,
        scratch: &mut String,
        cancel: Cancellation<'_>,
    ) -> Result<()> {
        self.observe_scope(
            ObservedScope::from_attachment(item.attachment),
            item.value,
            scratch,
            cancel,
        )
    }
    /// Observe membership without constructing a path, ply or provenance.
    /// Incomplete source traversal must still be reported to finish().
    #[inline]
    pub fn observe_scope(
        &mut self,
        scope: ObservedScope,
        item: Value<'_>,
        scratch: &mut String,
        cancel: Cancellation<'_>,
    ) -> Result<()> {
        cancel.check()?;
        let scope = scope.matches(self.compiled.predicate.scope);
        if scope == Truth::No {
            return Ok(());
        }
        let value = match (&self.compiled.predicate.criterion, item) {
            (Criterion::Any, _) => Truth::Yes,
            (_, Value::Opaque) => Truth::Unknown,
            (_, Value::OtherKnown) => Truth::No,
            (Criterion::Text { .. }, Value::Text(t)) => {
                scratch.clear();
                fold_into(t, scratch);
                if self
                    .compiled
                    .needle
                    .as_ref()
                    .expect("compiled text")
                    .matches_folded(scratch)
                {
                    Truth::Yes
                } else {
                    Truth::No
                }
            }
            (Criterion::WholeWord(_), Value::Text(t)) => {
                scratch.clear();
                fold_into(t, scratch);
                if self
                    .compiled
                    .needle
                    .as_ref()
                    .expect("compiled text")
                    .matches_whole_word_folded(scratch)
                {
                    Truth::Yes
                } else {
                    Truth::No
                }
            }
            (Criterion::WholeWord(_), Value::Kind(Kind::Text)) => Truth::Unknown,
            (Criterion::Text { .. }, Value::Kind(Kind::Text))
            | (Criterion::Symbol(_), Value::Kind(Kind::Symbol)) => Truth::Unknown,
            (Criterion::Symbol(n), Value::Symbol(m)) if *n == m => Truth::Yes,
            (Criterion::Symbol(n), Value::Symbols(v)) => {
                if v.contains(n) {
                    Truth::Yes
                } else {
                    Truth::No
                }
            }
            (Criterion::Kind(k), v) => {
                let kind = match v {
                    Value::Text(_) => Kind::Text,
                    Value::Symbol(_) | Value::Symbols(_) => Kind::Symbol,
                    Value::Kind(k) => k,
                    _ => return Err(QueryError::Unsupported("annotation value")),
                };
                if *k == kind { Truth::Yes } else { Truth::No }
            }
            _ => Truth::No,
        };
        let both = if value == Truth::No {
            Truth::No
        } else if scope == Truth::Yes && value == Truth::Yes {
            Truth::Yes
        } else {
            Truth::Unknown
        };
        if both == Truth::Yes || self.truth == Truth::No {
            self.truth = both;
        }
        Ok(())
    }
    pub fn matched(&self) -> bool {
        self.truth == Truth::Yes
    }
    pub fn finish(self, complete: bool) -> Truth {
        if !complete && self.truth != Truth::Yes {
            Truth::Unknown
        } else {
            self.truth
        }
    }
}
/// A backend may borrow the native bytes and reuse its decoding scratch.
/// Visitors need not allocate an annotation vector or decode move bodies.
pub trait BorrowedAnnotations {
    fn visit_annotations(
        &self,
        demand: Demand,
        visit: impl FnMut(AnnotationRef<'_>) -> Result<()>,
        cancel: Cancellation<'_>,
    ) -> Result<bool>;
    fn evaluate(
        &self,
        predicate: &Compiled,
        scratch: &mut String,
        cancel: Cancellation<'_>,
    ) -> Result<Truth> {
        let mut scan = predicate.scan();
        let complete = self.visit_annotations(
            predicate.demand(),
            |item| scan.observe(item, scratch, cancel),
            cancel,
        )?;
        Ok(scan.finish(complete))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn pred(scope: Scope, criterion: Criterion) -> Compiled {
        Compiled::new(&Predicate::new(scope, criterion)).unwrap()
    }
    fn item<'a>(attachment: Attachment<'a>, value: Value<'a>) -> AnnotationRef<'a> {
        AnnotationRef::new(attachment, value, None)
    }
    #[test]
    fn scope_only_matches_original_attachment_truth_table() {
        use Truth::*;
        let attachments = [
            Attachment::Record,
            Attachment::Initial { path: &[2, 0] },
            Attachment::Move {
                path: &[],
                ply: 7,
                placement: Placement::Before,
            },
            Attachment::Move {
                path: &[3, 0],
                ply: 7,
                placement: Placement::After,
            },
            Attachment::UnresolvedMove {
                stored_index: 42,
                placement: Placement::Unspecified,
            },
            Attachment::Unknown,
        ];
        let scopes = [
            Scope::Any,
            Scope::Record,
            Scope::Initial,
            Scope::MainlineMove,
            Scope::VariationMove,
        ];
        // Independent frozen truth table, not a comparison of two aliases.
        let expected = [
            [Yes, Yes, Yes, Yes, Yes, Yes],
            [Yes, No, No, No, No, Unknown],
            [No, Yes, No, No, No, Unknown],
            [No, No, Yes, No, Unknown, Unknown],
            [No, No, No, Yes, Unknown, Unknown],
        ];
        assert_eq!(std::mem::size_of::<ObservedScope>(), 1);
        for (i, scope) in scopes.into_iter().enumerate() {
            let p = pred(scope, Criterion::Any);
            for (j, attachment) in attachments.into_iter().enumerate() {
                let mut scan = p.scan();
                scan.observe_scope(
                    ObservedScope::from_attachment(attachment),
                    Value::Opaque,
                    &mut String::new(),
                    Cancellation::default(),
                )
                .unwrap();
                assert_eq!(scan.finish(true), expected[i][j]);
                for criterion in [
                    Criterion::Any,
                    Criterion::Kind(Kind::Text),
                    Criterion::WholeWord("cafe".into()),
                    Criterion::Text {
                        value: "cafe".into(),
                        mode: TextMatch::Contains,
                    },
                    Criterion::Symbol(3),
                ] {
                    let p = pred(scope, criterion);
                    for value in [
                        Value::Text("Un café!"),
                        Value::Text("absent"),
                        Value::Symbol(3),
                        Value::Symbols(&[1, 3]),
                        Value::Kind(Kind::Text),
                        Value::Opaque,
                        Value::OtherKnown,
                    ] {
                        let mut full = p.scan();
                        let mut compact = p.scan();
                        full.observe(
                            item(attachment, value),
                            &mut String::new(),
                            Cancellation::default(),
                        )
                        .unwrap();
                        compact
                            .observe_scope(
                                ObservedScope::from_attachment(attachment),
                                value,
                                &mut String::new(),
                                Cancellation::default(),
                            )
                            .unwrap();
                        assert_eq!(full.finish(true), compact.finish(true));
                    }
                }
            }
        }
        let p = pred(Scope::Any, Criterion::Any);
        let stopped = || true;
        assert!(
            p.scan()
                .observe_scope(
                    ObservedScope::Record,
                    Value::Opaque,
                    &mut String::new(),
                    Cancellation(Some(&stopped))
                )
                .is_err()
        );
    }
    #[test]
    fn complete_absence_and_incomplete_source_are_distinct() {
        let p = pred(Scope::Any, Criterion::Any);
        assert_eq!(p.scan().finish(true), Truth::No);
        assert_eq!(p.scan().finish(false), Truth::Unknown);
        let mut scan = p.scan();
        scan.observe(
            item(Attachment::Unknown, Value::Opaque),
            &mut String::new(),
            Cancellation::default(),
        )
        .unwrap();
        assert_eq!(scan.finish(false), Truth::Yes);
    }
    #[test]
    fn unresolved_branch_and_opaque_kind_are_not_absence() {
        let p = pred(Scope::VariationMove, Criterion::Symbol(3));
        let mut scan = p.scan();
        scan.observe(
            item(
                Attachment::UnresolvedMove {
                    stored_index: 0,
                    placement: Placement::Unspecified,
                },
                Value::Symbol(3),
            ),
            &mut String::new(),
            Cancellation::default(),
        )
        .unwrap();
        assert_eq!(scan.finish(true), Truth::Unknown);
        let p = pred(Scope::Any, Criterion::Kind(Kind::Training));
        let mut scan = p.scan();
        scan.observe(
            item(Attachment::Record, Value::Opaque),
            &mut String::new(),
            Cancellation::default(),
        )
        .unwrap();
        assert_eq!(scan.finish(true), Truth::Unknown);
    }
    #[test]
    fn comments_are_separate_and_whole_word_is_canonical() {
        let p = pred(
            Scope::Any,
            Criterion::Text {
                value: "abcd".into(),
                mode: TextMatch::Contains,
            },
        );
        let mut scan = p.scan();
        let mut scratch = String::from("metadata");
        for t in ["ab", "cd"] {
            scan.observe(
                item(Attachment::Record, Value::Text(t)),
                &mut scratch,
                Cancellation::default(),
            )
            .unwrap();
        }
        assert_eq!(
            scan.finish(true),
            Truth::No,
            "must not concatenate comments or metadata"
        );
        let p = pred(Scope::Any, Criterion::WholeWord("cafe".into()));
        let mut scan = p.scan();
        scan.observe(
            item(Attachment::Record, Value::Text("caféteria")),
            &mut scratch,
            Cancellation::default(),
        )
        .unwrap();
        assert!(!scan.matched());
        scan.observe(
            item(Attachment::Record, Value::Text("Un café!")),
            &mut scratch,
            Cancellation::default(),
        )
        .unwrap();
        assert_eq!(scan.finish(true), Truth::Yes);
    }
    #[test]
    fn text_and_scope_use_same_folded_needle() {
        let p = pred(
            Scope::VariationMove,
            Criterion::Text {
                value: "cafe".into(),
                mode: TextMatch::Contains,
            },
        );
        let mut scan = p.scan();
        let mut scratch = String::new();
        scan.observe(
            item(Attachment::Record, Value::Text("café")),
            &mut scratch,
            Cancellation::default(),
        )
        .unwrap();
        assert!(!scan.matched());
        scan.observe(
            item(
                Attachment::Move {
                    path: &[0, 0],
                    ply: 1,
                    placement: Placement::After,
                },
                Value::Text("Un café"),
            ),
            &mut scratch,
            Cancellation::default(),
        )
        .unwrap();
        assert!(scan.matched());
    }
}
