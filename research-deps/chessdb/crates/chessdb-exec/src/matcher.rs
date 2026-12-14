//! Experimental extraction of CBVault v0.4.0's compiled position matcher.
//! Original source: cbvault query/position.rs, contributor Tulio Vianna and
//! maintainer integration (MIT), revision 09326bbcd8232ac766ff0d5530d38267db956930.
//! Compile the canonical FragmentCondition. Native replay
//! and branch traversal stay in the caller.
use chessdb::query::{FragmentCondition, Result};
use chessdb::{Fragment, Man};
use gigachess::{Board, Color, Role};

/// One board compiled for one orientation: bitboards per colour and role
/// (`[colour][role]`, colours as `Color::index`) and per colour for jokers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Masks {
    pieces: [[u64; 6]; 2],
    any: [u64; 2],
}

impl Masks {
    fn of(fragment: &Fragment, flip_files: bool, flip_ranks: bool) -> Masks {
        let mut m = Masks::default();
        for &(sq, man) in &fragment.men {
            let mut sq = sq;
            if flip_files {
                sq ^= 7;
            }
            let man = if flip_ranks {
                sq ^= 56;
                man.swapped()
            } else {
                man
            };
            let bit = 1u64 << sq;
            match man {
                Man::Piece(c, r) => m.pieces[c.index()][r.index()] |= bit,
                Man::Any(c) => m.any[c.index()] |= bit,
            }
        }
        m
    }
}

const COLOURS: [Color; 2] = [Color::Black, Color::White];
const ROLES: [Role; 6] = [
    Role::Pawn,
    Role::Knight,
    Role::Bishop,
    Role::Rook,
    Role::Queen,
    Role::King,
];

/// Only non-empty selectors are retained. A query about one piece no
/// longer inspects every color/role mask for every board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Check {
    color: Color,
    role: Option<Role>,
    need: u64,
    banned: u64,
    alternatives: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Oriented {
    checks: Box<[Check]>,
    has_alternatives: bool,
}

impl Oriented {
    fn compile(look_for: Masks, or: Masks, exclude: Masks) -> Self {
        let mut checks = Vec::new();
        let mut add = |color, role, need, banned, alternatives| {
            if need | banned | alternatives != 0 {
                checks.push(Check {
                    color,
                    role,
                    need,
                    banned,
                    alternatives,
                });
            }
        };
        for c in COLOURS {
            let i = c.index();
            add(c, None, look_for.any[i], exclude.any[i], or.any[i]);
            for r in ROLES {
                let j = r.index();
                add(
                    c,
                    Some(r),
                    look_for.pieces[i][j],
                    exclude.pieces[i][j],
                    or.pieces[i][j],
                );
            }
        }
        // Equality and ordering remain canonical. Put mandatory selectors
        // first so alternative-only selectors can stop once one matches.
        checks.sort_by_key(|c| c.need | c.banned == 0);
        let has_alternatives = checks.iter().any(|c| c.alternatives != 0);
        Self {
            checks: checks.into_boxed_slice(),
            has_alternatives,
        }
    }
    #[inline]
    fn holds(&self, board: &Board) -> bool {
        let mut any_or = !self.has_alternatives;
        for check in &self.checks {
            if any_or && check.need | check.banned == 0 {
                break;
            }
            let have = match check.role {
                None => board.occ_color(check.color),
                Some(role) => board.piece_bb(check.color, role),
            };
            if have & check.need != check.need || have & check.banned != 0 {
                return false;
            }
            any_or |= have & check.alternatives != 0;
        }
        any_or
    }
}

/// A compiled canonical fragment condition; temporal state belongs to ReplayPlan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    orientations: Vec<Oriented>,
}

impl Pattern {
    pub fn new(query: &FragmentCondition) -> Result<Self> {
        query.validate()?;
        let mut orientations: Vec<Oriented> = Vec::with_capacity(4);
        let mut add = |flip_files: bool, flip_ranks: bool| {
            let o = Oriented::compile(
                Masks::of(&query.look_for, flip_files, flip_ranks),
                Masks::of(&query.alternatives, flip_files, flip_ranks),
                Masks::of(&query.exclude, flip_files, flip_ranks),
            );
            // A symmetric fragment reflects onto itself: test it once.
            if !orientations.contains(&o) {
                orientations.push(o);
            }
        };
        add(false, false);
        // The axis is the one each box names: "Vertical" reflects the files
        // across the vertical axis, "Horizontal" the ranks (and colours)
        // across the horizontal one.
        if query.mirror_vertical {
            add(true, false);
        }
        if query.mirror_horizontal {
            add(false, true);
        }
        if query.mirror_horizontal && query.mirror_vertical {
            add(true, true);
        }
        Ok(Self { orientations })
    }

    #[inline]
    pub fn holds(&self, board: &Board) -> bool {
        self.orientations.iter().any(|o| o.holds(board))
    }
}

pub use chessdb::matcher::{material_holds, pawns_hold};
