use crate::matcher::Pattern;
use chessdb::query::{FragmentCondition, Persistence, VariationScope, Window};
use chessdb::{Fragment, Man, MoveNumbering};
use gigachess::{Board, Color, Role, Square};

fn expected(q: &FragmentCondition, b: &Board) -> bool {
    for h in [false, true] {
        for v in [false, true] {
            if h && !q.mirror_horizontal || v && !q.mirror_vertical {
                continue;
            }
            let one = |(sq, man): (u8, Man)| {
                let sq = sq ^ (if h { 56 } else { 0 }) ^ (if v { 7 } else { 0 });
                let swap = |c| {
                    if c == Color::White {
                        Color::Black
                    } else {
                        Color::White
                    }
                };
                let man = if h {
                    match man {
                        Man::Piece(c, r) => Man::Piece(swap(c), r),
                        Man::Any(c) => Man::Any(swap(c)),
                    }
                } else {
                    man
                };
                b.piece_at(Square::from_coords(sq % 8, sq / 8))
                    .is_some_and(|p| match man {
                        Man::Piece(c, r) => p.color == c && p.role == r,
                        Man::Any(c) => p.color == c,
                    })
            };
            if q.look_for.men.iter().copied().all(one)
                && (q.alternatives.is_empty() || q.alternatives.men.iter().copied().any(one))
                && !q.exclude.men.iter().copied().any(one)
            {
                return true;
            }
        }
    }
    false
}
#[test]
fn independent_square_oracle() {
    let boards = [
        Board::startpos(),
        gigachess::fen::parse_fen("4k3/1p6/8/3P4/3b4/8/2N5/4K3 w - - 0 19").unwrap(),
    ];
    let mut x = 7u32;
    let mut next = || {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        x
    };
    let roles = [
        Role::Pawn,
        Role::Knight,
        Role::Bishop,
        Role::Rook,
        Role::Queen,
        Role::King,
    ];
    let mut man = || {
        let n = next();
        let color = if n & 64 == 0 {
            Color::White
        } else {
            Color::Black
        };
        (
            (n & 63) as u8,
            if n & 128 == 0 {
                Man::Any(color)
            } else {
                Man::Piece(color, roles[((n >> 8) % 6) as usize])
            },
        )
    };
    for i in 0..4096 {
        let mut q = FragmentCondition::new(Fragment { men: vec![man()] });
        q.alternatives = Fragment {
            men: vec![man(), man()],
        };
        q.exclude = Fragment { men: vec![man()] };
        q.mirror_horizontal = i & 1 != 0;
        q.mirror_vertical = i & 2 != 0;
        q.validate().unwrap();
        let p = Pattern::new(&q).unwrap();
        for b in &boards {
            assert_eq!(p.holds(b), expected(&q, b), "{q:?}");
        }
    }
}
#[test]
fn deliberate_mirror_or_exclude_controls() {
    let b = Board::startpos();
    for (look, or, exclude, mirror, want) in [
        (
            (12, Man::Piece(Color::White, Role::Pawn)),
            (4, Man::Any(Color::White)),
            (28, Man::Any(Color::Black)),
            false,
            true,
        ),
        (
            (12, Man::Piece(Color::White, Role::Pawn)),
            (4, Man::Any(Color::Black)),
            (28, Man::Any(Color::Black)),
            false,
            false,
        ),
        (
            (52, Man::Piece(Color::Black, Role::Pawn)),
            (60, Man::Any(Color::Black)),
            (36, Man::Any(Color::White)),
            true,
            true,
        ),
        (
            (12, Man::Piece(Color::White, Role::Pawn)),
            (4, Man::Any(Color::White)),
            (12, Man::Any(Color::White)),
            false,
            false,
        ),
    ] {
        let mut q = FragmentCondition::new(Fragment { men: vec![look] });
        q.alternatives = Fragment { men: vec![or] };
        q.exclude = Fragment { men: vec![exclude] };
        q.mirror_horizontal = mirror;
        assert_eq!(expected(&q, &b), want);
        assert_eq!(Pattern::new(&q).unwrap().holds(&b), want);
    }
}
#[test]
fn branch_local_and_inclusive() {
    let w = Window::new(10, 10, 2, MoveNumbering::Fen, VariationScope::AllVariations).unwrap();
    let mut t = Persistence::default();
    assert_eq!(t.observe(w, 0, 9, true), None);
    assert_eq!(t.observe(w, 1, 10, true), None);
    let parent = t;
    assert_eq!(t.observe(w, 2, 11, true), None);
    t = parent;
    assert_eq!(t.observe(w, 2, 10, true), Some(1));
}
#[test]
fn id_width_checked() {
    assert_eq!(
        u32::try_from(chessdb::GameId::from(u32::MAX)).unwrap(),
        u32::MAX
    );
    assert!(u32::try_from(chessdb::GameId(u64::from(u32::MAX) + 1)).is_err());
}
