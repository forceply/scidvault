"""Independent Chess960 custom-start edge corpus with branch-local state."""
import sys
from pathlib import Path
import chess
import chess.pgn


def line(node, board, moves):
    for uci in moves:
        mv = chess.Move.from_uci(uci)
        assert not mv or mv in board.legal_moves, (board.fen(), uci)
        node = node.add_variation(mv, comment=f"move {uci} at {board.fullmove_number}")
        if mv.promotion:
            node.nags.add(3)
        board.push(mv)


def game(index, fen, main, alternatives):
    board = chess.Board(fen, chess960=True)
    assert board.is_valid(), fen
    g = chess.pgn.Game()
    g.setup(board)
    g.headers.update(Event="Independent Chess960 edge", Round=str(index), Date="2026.02.03",
                     Site="Test", White="Alpha", Black="Beta", Variant="Chess960",
                     FEN=board.shredder_fen())
    g.comment = "custom start"
    line(g, board.copy(stack=False), main)
    for prefix, alternative in alternatives:
        b = board.copy(stack=False)
        node = g
        for uci in prefix:
            mv = chess.Move.from_uci(uci)
            node = next(n for n in node.variations if n.move == mv)
            b.push(mv)
        assert not any(n.move.uci() == alternative[0] for n in node.variations)
        line(node, b, alternative)
    return g


def main(path):
    cases = [
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 37",
         ("e5d6", "e8f7", "d6d7", "f7e6", "d7d8n"),
         [(("e5d6","e8f7","d6d7","f7e6"), ("d7d8" + piece,)) for piece in "brq"]),
        ("4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 55",
         ("e4d3", "e1f2", "d3d2", "f2e3", "d2d1n"),
         [(("e4d3","e1f2","d3d2","f2e3"), ("d2d1" + piece,)) for piece in "brq"]),
        ("k6r/6P1/8/8/8/8/8/4K3 w - - 0 19",
         ("g7h8n",), [((), ("g7h8" + piece,)) for piece in "brq"]),
        ("4k3/8/8/8/8/8/1p6/R6K b - - 0 81",
         ("b2a1n",), [((), ("b2a1" + piece,)) for piece in "brq"]),
        ("3k4/8/8/8/8/8/8/R3K3 w - - 17 80",
         ("0000", "d8c7", "a1a2"), [((), ("a1a3", "d8c7"))]),
    ]
    with Path(path).open("w", encoding="utf-8") as output:
        for i, (fen, mainline, alternatives) in enumerate(cases, 1):
            print(game(i, fen, mainline, alternatives), file=output, end="\n\n")
    print(len(cases))


if __name__ == "__main__":
    main(sys.argv[1])
