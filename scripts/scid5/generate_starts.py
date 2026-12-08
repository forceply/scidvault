"""Independent, deterministic corpus covering all 960 legal start positions."""
import random
import sys

import chess
import chess.pgn


def play_line(board, node, rng, plies, exclude_first=None):
    for ply in range(plies):
        moves = sorted(board.legal_moves, key=lambda move: move.uci())
        if ply == 0 and exclude_first is not None:
            moves = [move for move in moves if move != exclude_first]
        if not moves:
            break
        move = rng.choice(moves)
        node = node.add_variation(move, comment=f"ply {ply + 1}")
        board.push(move)


def main(path):
    with open(path, "w", encoding="utf-8") as output:
        for index in range(960):
            board = chess.Board.from_chess960_pos(index)
            game = chess.pgn.Game()
            game.setup(board)
            game.headers["Variant"] = "Chess960"
            game.headers["FEN"] = board.shredder_fen()
            game.headers["Event"] = "Independent Chess960 starts"
            game.headers["Round"] = str(index + 1)
            game.headers["White"] = "White"
            game.headers["Black"] = "Black"
            game.headers["Date"] = "2026.01.01"
            game.comment = f"start {index}"
            rng = random.Random(index + 960)
            play_line(board.copy(stack=False), game, rng, 16)
            play_line(board.copy(stack=False), game, rng, 6,
                      exclude_first=game.variations[0].move)
            print(game, file=output, end="\n\n")
    print(960)


if __name__ == "__main__":
    main(sys.argv[1])
