"""Original independent castling-geometry fixture. No SCID native inputs."""
import chess
import chess.pgn
import sys
with open(sys.argv[1],"w",encoding="utf-8") as out:
    count=0
    for color in (chess.WHITE,chess.BLACK):
        for k in range(8):
            for r in range(8):
                if k==r:continue
                b=chess.Board(None,chess960=True)
                rank=0 if color else 7
                b.set_piece_at(chess.square(k,rank),chess.Piece(chess.KING,color))
                b.set_piece_at(chess.square(r,rank),chess.Piece(chess.ROOK,color))
                b.set_piece_at(chess.square((r+3)%8,7-rank),chess.Piece(chess.KING,not color))
                b.turn=color
                b.castling_rights=chess.BB_SQUARES[chess.square(r,rank)]
                if not b.is_valid():continue
                castles=list(b.generate_castling_moves())
                if not castles:continue
                assert len(castles)==1
                g=chess.pgn.Game()
                g.setup(b)
                g.headers["Variant"]="Chess960"
                g.headers["FEN"]=b.shredder_fen()
                g.headers["Event"]="SCID5 independent geometry"
                g.headers["White"]="White"
                g.headers["Black"]="Black"
                g.headers["Date"]="2025.01.01"
                g.comment="initial"
                node=g.add_variation(castles[0],comment="castle",nags=[1])
                b.push(castles[0])
                # A later rook move catches slot-map corruption after castling.
                for reply in sorted(b.legal_moves,key=lambda m:m.uci()):
                    b.push(reply)
                    rook_moves=[m for m in b.legal_moves if b.piece_type_at(m.from_square)==chess.ROOK]
                    if rook_moves:
                        node.add_variation(reply).add_variation(sorted(rook_moves,key=lambda m:m.uci())[0],comment="rook after castle")
                        b.pop()
                        break
                    b.pop()
                print(g,file=out,end="\n\n")
                count+=1
print(count)
