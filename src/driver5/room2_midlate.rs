//! P12/P13 evaluation only. Compare the existing reachability candidate
//! set with a conjunction of independently verified material bounds.
//! No new index and no modification of the production query path.
use super::*;
use chessdb::{
    MoveNumbering,
    material::{Count, MaterialCondition, SideMaterial},
    query::{BoardAtom, ExactPosition, Expr, PositionSearch, RecordAtom, VariationScope, Window},
};
use gigachess::{Board, Color, Role};

pub(crate) struct Target {
    pub label: &'static str,
    pub source_id: usize,
    pub ply: usize,
    pub board: Board,
}
pub(crate) struct Scan {
    pub ids: Vec<GameId>,
    pub eligible: usize,
    pub reachability_rejected: usize,
    pub additional_material_rejected: usize,
    pub validated_bodies: usize,
}
pub(crate) fn exact_query(board: &Board) -> Result<Query> {
    Ok(Query::new(Expr::atom(RecordAtom::Exists(
        PositionSearch::new(
            Expr::atom(BoardAtom::Exact(ExactPosition::from_board(board))),
            Window::new(
                1,
                u16::MAX,
                1,
                MoveNumbering::Relative,
                VariationScope::Mainline,
            )?,
        )?,
    ))))
}
fn exact_material(target: &ExactPosition) -> MaterialCondition {
    let side = |color| {
        let count = |role| {
            Some(Count::exactly(
                target.piece_bb(color, role).count_ones() as i8
            ))
        };
        SideMaterial {
            pawns: count(Role::Pawn),
            knights: count(Role::Knight),
            bishops: count(Role::Bishop),
            rooks: count(Role::Rook),
            queens: count(Role::Queen),
            ..Default::default()
        }
    };
    MaterialCondition {
        white: side(Color::White),
        black: side(Color::Black),
        ..Default::default()
    }
}
impl Session5<'_> {
    pub(crate) fn midlate_targets(&self) -> Result<Vec<Target>> {
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        let mut scratch = codec::Scratch::default();
        let stop = || self.cancel.check().is_err();
        let mut targets = Vec::new();
        let len = self.source.len();
        if len == 0 {
            return Err(Error::NotFound);
        }
        for i in [0, len / 2, len - 1] {
            let row = self.source.row(i).ok_or(Error::NotFound)?;
            let body = reader.record_bytes(i).map_err(source_error)?;
            let mut boards = Vec::new();
            codec::scan_variant_cancelable::<true>(
                body,
                &mut scratch,
                row.chess960(),
                Some(&stop),
                |ev| {
                    if let codec::Event::Start { board, .. }
                    | codec::Event::Move {
                        depth: 0, board, ..
                    } = ev
                    {
                        boards.push(*board);
                    }
                },
            )
            .map_err(|e| source_error(e.into()))?;
            if boards.len() < 9 {
                continue;
            }
            for (label, ply) in [
                ("midgame", boards.len() / 2),
                ("late", boards.len() * 3 / 4),
                ("terminal", boards.len() - 1),
            ] {
                targets.push(Target {
                    label,
                    source_id: i,
                    ply,
                    board: boards[ply],
                });
            }
        }
        if targets.is_empty() {
            return Err(Error::Invalid("no suitable midgame target".into()));
        }
        Ok(targets)
    }
    pub(crate) fn midlate_scan(&self, q: &Query, use_material: bool) -> Result<Scan> {
        let stopped = || self.cancel.check().is_err();
        let cancel = Cancellation(Some(&stopped));
        cancel.check()?;
        let plan = search::compile(q)?;
        let target = plan
            .exact_target()
            .ok_or(Error::Invalid("diagnostic exact plan".into()))?;
        let probe = codec::reachability::Probe::new(target);
        let material = chessdb_exec::material::Material::new(&exact_material(target))?;
        let reach = self
            .reachability
            .get()
            .ok_or(Error::Invalid("reachability absent".into()))?;
        let mat = self
            .material
            .get()
            .ok_or(Error::Invalid("material certificate absent".into()))?;
        let mut reader = self.source.sequential(1 << 20).map_err(source_error)?;
        let mut prefix = codec::Scratch::default();
        let mut executor = search::Executor::new(&plan);
        let mut result = Scan {
            ids: Vec::new(),
            eligible: 0,
            reachability_rejected: 0,
            additional_material_rejected: 0,
            validated_bodies: 0,
        };
        for i in 0..self.source.len() {
            cancel.check()?;
            let row = self.source.row(i).ok_or(Error::NotFound)?;
            if row.flags() & 8 != 0 {
                continue;
            }
            result.eligible += 1;
            if reach.excludes(i, row, probe) {
                result.reachability_rejected += 1;
                continue;
            }
            let excluded =
                mat.contains(i) && !material.may_match_bounds(&material_bounds(row.material()));
            result.additional_material_rejected += usize::from(excluded);
            if use_material && excluded {
                continue;
            }
            result.validated_bodies += 1;
            let found = if reach.contains(i) {
                let body = reader.record_bytes(i).map_err(source_error)?;
                search::native_exact_certified_variant::<true>(
                    body,
                    row.chess960(),
                    target,
                    &mut prefix,
                    cancel,
                )?
            } else {
                self.native_membership(i, &mut reader, &mut executor, cancel)?
            };
            if found {
                // Keep an explicit finite diagnostic ID budget.
                if result.ids.len() == 100_000 {
                    return Err(Error::ResourceLimit);
                }
                result
                    .ids
                    .try_reserve(1)
                    .map_err(|_| Error::ResourceLimit)?;
                result.ids.push(GameId(i as u64));
            }
        }
        cancel.check()?;
        Ok(result)
    }
}
