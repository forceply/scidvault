// SPDX-License-Identifier: MIT
// Copyright (c) 2026 cbvault Contributors. Material search by Tulio Vianna;
// corrections and bitboard optimization by Alexey Streltsov.
// Extracted from cbvault 252ea14d50392a7daf08a700238a60d17b584730; see LICENSE.
//! The "Material" page of ChessBase's search dialog: how many men of each kind
//! each side has, and the shape of the pawns, at some point of a game's main
//! line.
//!
//! [`MaterialCondition`] holds the page's boxes, as ChessBase's own help describes
//! them:
//!
//! - **Per side, a minimum and a maximum** of queens, rooks, bishops, knights,
//!   pawns, minor pieces (bishops and knights together) and the total, which
//!   counts the king and the pieces, pawns not included (as ChessBase counts
//!   it: "No pieces" with Total 1-1 finds the games without pieces). A box left empty accepts any
//!   number.
//! - **Per side, the pawn boxes** Doubled, Passed, Connected, Isolated and
//!   Backward: at least one pawn of the side is so, and their "!" forms: none
//!   is. Several boxes must all hold.
//! - **Ignore colours**: the sides may be swapped, pawn boxes included.
//! - **Difference**: Black's boxes hold Black's count minus White's.
//! - **Total**: White's boxes hold both sides together; Black's are unused.
//! - **Opposite / Even bishops**: each side has a single bishop, on squares of
//!   different / the same colour.
//! - **Good / Bad bishop**: a side has a bishop with most of its own pawns on
//!   the other colour and most of the enemy's on its own (good), or the
//!   reverse (bad). Both boxes: one side has a good bishop, the other a bad
//!   one.
//! - **Symmetric / Not symmetric**: the two sides have as many pawns on every
//!   file, or not.
//! - **Both wings / One wing**: there are pawns on files a-d and on e-h, or all
//!   pawns stand on one half.
//!
//! Temporal windows and persistence belong to PositionSearch, not this board predicate.
//!
//! "Tablebases", "Blocked" and "Not blocked" are refused: what ChessBase finds
//! with them is not established. For "Blocked", every reading tried (one side,
//! both sides, with captures, by any man) missed ChessBase's count on the Mega
//! Database 2026 by 7% or more.

use gigachess::{Board, Color, Role};

use crate::query::QueryError;

/// A minimum and a maximum, both inclusive. Negative values are meaningful
/// only for Black's boxes under [`MaterialCondition::difference`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Count {
    /// The minimum.
    pub min: i8,
    /// The maximum.
    pub max: i8,
}

impl Count {
    /// Exactly `n`.
    pub fn exactly(n: i8) -> Count {
        Count { min: n, max: n }
    }

    #[inline]
    pub fn contains(self, n: i8) -> bool {
        self.min <= n && n <= self.max
    }
}

/// The pawn boxes of one side: `Some(true)` for the box ("at least one pawn
/// is"), `Some(false)` for its "!" form ("no pawn is"), `None` for neither.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PawnFlags {
    /// Two pawns of the side on one file.
    pub doubled: Option<bool>,
    /// A pawn no enemy pawn can stop: none ahead on its file or the next ones.
    pub passed: Option<bool>,
    /// A pawn with a pawn of the side on a neighbouring file.
    pub connected: Option<bool>,
    /// A pawn with no pawn of the side on the neighbouring files.
    pub isolated: Option<bool>,
    /// A pawn no pawn of its side beside or behind can defend, whose square
    /// in front an enemy pawn attacks.
    pub backward: Option<bool>,
}

impl PawnFlags {
    pub fn is_empty(&self) -> bool {
        *self == PawnFlags::default()
    }
}

/// One side's boxes. `None` accepts any number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideMaterial {
    /// Queens.
    pub queens: Option<Count>,
    /// Rooks.
    pub rooks: Option<Count>,
    /// Bishops.
    pub bishops: Option<Count>,
    /// Knights.
    pub knights: Option<Count>,
    /// Pawns.
    pub pawns: Option<Count>,
    /// "Minor pieces": bishops and knights together.
    pub minors: Option<Count>,
    /// "Total": the king and the pieces, pawns not included.
    pub total: Option<Count>,
    /// The pawn boxes.
    pub pawn_flags: PawnFlags,
}

impl SideMaterial {
    pub fn counts(&self) -> [Option<Count>; 7] {
        [
            self.queens,
            self.rooks,
            self.bishops,
            self.knights,
            self.pawns,
            self.minors,
            self.total,
        ]
    }
}

/// The "Material" search predicate.
///
/// Defaults: every box empty and unticked. Windows are separate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MaterialCondition {
    /// White's boxes.
    pub white: SideMaterial,
    /// Black's boxes.
    pub black: SideMaterial,
    /// "Ignore colours".
    pub ignore_colours: bool,
    /// "Difference": Black's boxes hold Black's count minus White's.
    pub difference: bool,
    /// "Total": White's boxes hold both sides together.
    pub total: bool,
    /// "Tablebases": refused, its meaning is not established.
    pub tablebases: bool,
    /// "Opposite bishops".
    pub opposite_bishops: bool,
    /// "Even bishops".
    pub even_bishops: bool,
    /// "Good bishop".
    pub good_bishop: bool,
    /// "Bad bishop".
    pub bad_bishop: bool,
    /// "Blocked": refused, no reading measured matches ChessBase.
    pub blocked: bool,
    /// "Not blocked": refused, ChessBase's two descriptions disagree.
    pub not_blocked: bool,
    /// "Symmetric".
    pub symmetric: bool,
    /// "Not symmetric".
    pub not_symmetric: bool,
    /// "Both wings".
    pub both_wings: bool,
    /// "One wing".
    pub one_wing: bool,
}

impl MaterialCondition {
    /// The material of `board`, exactly: ChessBase's "Position Setup" button.
    pub fn from_board(board: &Board) -> MaterialCondition {
        let side = |c: Color| {
            let n = |r: Role| Some(Count::exactly(board.piece_bb(c, r).count_ones() as i8));
            SideMaterial {
                queens: n(Role::Queen),
                rooks: n(Role::Rook),
                bishops: n(Role::Bishop),
                knights: n(Role::Knight),
                pawns: n(Role::Pawn),
                ..SideMaterial::default()
            }
        };
        MaterialCondition {
            white: side(Color::White),
            black: side(Color::Black),
            ..MaterialCondition::default()
        }
    }

    /// Checks the page is answerable, before any database I/O.
    pub fn validate(&self) -> Result<(), QueryError> {
        use QueryError::{Invalid, Unsupported};
        if self.tablebases {
            return Err(Unsupported(
                "\"Tablebases\": what ChessBase finds with it is not established",
            ));
        }
        if self.blocked {
            return Err(Unsupported(
                "\"Blocked\": no reading measured matches what ChessBase finds",
            ));
        }
        if self.not_blocked {
            return Err(Unsupported(
                "\"Not blocked\": ChessBase's descriptions of it disagree",
            ));
        }
        if self.total && self.difference {
            return Err(Invalid("Total and Difference exclude each other"));
        }
        // i8::MIN represents an open lower bound in the text parser.
        // Absolute ranges cannot explicitly require negative counts.
        let invalid_absolute = |c: Count| c.max < 0 || (c.min < 0 && c.min != i8::MIN);
        if self
            .white
            .counts()
            .into_iter()
            .flatten()
            .any(invalid_absolute)
            || (!self.total
                && !self.difference
                && self
                    .black
                    .counts()
                    .into_iter()
                    .flatten()
                    .any(invalid_absolute))
        {
            return Err(Invalid("negative absolute material count"));
        }
        let all = self.white.counts().into_iter().chain(self.black.counts());
        if all.flatten().any(|c| c.min > c.max) {
            return Err(Invalid("a material box has its minimum above its maximum"));
        }
        let pairs = [
            (
                self.opposite_bishops,
                self.even_bishops,
                "\"Opposite bishops\" and \"Even bishops\" exclude each other",
            ),
            (
                self.symmetric,
                self.not_symmetric,
                "\"Symmetric\" and \"Not symmetric\" exclude each other",
            ),
            (
                self.both_wings,
                self.one_wing,
                "\"Both wings\" and \"One wing\" exclude each other",
            ),
        ];
        if let Some((_, _, why)) = pairs.into_iter().find(|(a, b, _)| *a && *b) {
            return Err(Invalid(why));
        }
        Ok(())
    }
}
