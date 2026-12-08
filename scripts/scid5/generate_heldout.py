"""Independently authored SI5 edge corpus; no ScidVault reader/writer."""
from pathlib import Path
import sys
import chess
import chess.pgn

RATINGS = ("Elo", "Rating", "Rapid", "ICCF", "USCF", "DWZ", "ECF")
ECO = ("A00", "B20z4", "C99a", "D00b3", "E99z4", "A00a1", "B00")
DATES = ("1901.01.01", "2000.02.29", "2024.??.??", "2024.01.??",
         "????.??.??", "1999.12.31", "2047.12.31")


def main(path):
    with Path(path).open("w", encoding="utf-8") as out:
        for i, kind in enumerate(RATINGS):
            g = chess.pgn.Game()
            g.headers.update(Event="Held-out SI5 fields", Site="Independent",
                             Date=DATES[i], Round=str(i+1), White="Alpha",
                             Black="Beta", Result=("1-0", "0-1", "1/2-1/2", "*")[i%4])
            g.headers["White" + kind] = str(2000 + i)
            g.headers["Black" + RATINGS[(i+3)%7]] = str(2100 + i)
            g.headers["EventDate"] = "1900.12.31"
            g.headers["ECO"] = ECO[i]
            g.headers["WhiteCountry"] = "ISR"
            g.headers["BlackCountry"] = "FRA"
            g.headers["Annotator"] = "Independent café"
            g.headers["Opening"] = "Synthetic"
            g.headers["Variation"] = "Held out"
            g.headers["Source"] = "ForcePly test"
            g.headers["LongCustomTag"] = "é棋" * 40
            g.comment = "Initial"
            b = g.board()
            node = g
            for uci in ("e2e4", "0000", "g1f3", "b8c6"):
                m = chess.Move.from_uci(uci)
                assert not m or m in b.legal_moves
                node = node.add_variation(m, comment=f"after {uci}")
                b.push(m)
            print(g, file=out, end="\n\n")
    print(len(RATINGS))


if __name__ == "__main__":
    main(sys.argv[1])
