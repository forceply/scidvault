// Original isolated benchmark harness, compiled only inside the external
// SCID source checkout. No SCID code is linked into ScidVault.
#ifdef main
#undef main
#endif
#include "scidbase.h"
#include <chrono>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <stdexcept>
#include <string_view>
#include <string>
#include <algorithm>

using Clock = std::chrono::steady_clock;
static uint64_t ns(Clock::time_point t) {
    return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();
}
struct Sink {
    uint64_t moves=0, comments=0, nags=0, variations=0;
    std::string bytes;
    void byte(unsigned char c) { bytes.push_back(static_cast<char>(c)); }
    void number(uint64_t n) { for (int i=0;i<8;++i) { byte(n & 255); n >>= 8; } }
    void text(std::string_view s) { number(s.size()); bytes.append(s); }
    void annotation(const moveT* n) {
        if (!n->comment.empty()) { byte('C'); text(n->comment); ++comments; }
        // Preserve exact order and values. The comparison refuses unequal
        // attachment/order rather than equating aggregate counts.
        for (unsigned i=0;i<n->nagCount;++i) { byte('N'); number(n->nags[i]); ++nags; }
    }
    void move(const simpleMoveT& m) {
        char str[6]{};
        auto end=m.toLongNotation(str);
        // Standard UCI; upstream internally represents castle to rook.
        if (m.isCastle()) str[2]=m.isCastle()>0?'g':'c';
        byte('M'); text(std::string_view(str,end-str)); ++moves;
    }
    void line(const moveT* start, bool full) {
        if (!start || !start->startMarker()) throw std::runtime_error("line start");
        if (full) annotation(start);
        for (auto n=start->next; n && !n->endMarker(); n=n->next) {
            move(n->move());
            if (full) {
                annotation(n);
                for (auto alt=n->varChild; alt; alt=alt->varChild) {
                    byte('V'); ++variations;
                    line(alt, true);
                    byte('E');
                }
            }
        }
    }
    void header(const IndexEntry& e, const TagRoster& names) {
        auto c=e.GetRaw4bitsCounts();
        const uint64_t fields[] = {
            e.GetWhite(),e.GetBlack(),e.GetEvent(),e.GetSite(),e.GetRound(),
            (c>>4)&15u,c&15u,(c>>8)&15u,uint64_t(!e.isChessStd()),
            e.GetDate(),e.GetEventDate(),e.GetWhiteElo(),e.GetBlackElo(),
            e.GetWhiteRatingType(),e.GetBlackRatingType(),e.GetRawFlags(),
            e.GetNumHalfMoves(),e.GetOffset(),e.GetLength(),e.GetStoredLineCode(),
            e.GetFinalMatSig(),e.GetResult(),e.GetEcoCode()
        };
        for (auto v:fields) number(v);
        for (int j=0;j<9;++j) number(e.GetHomePawnData()[j]);
        for (auto name:{names.white,names.black,names.event,names.site,names.round}) text(name);
    }
};
int main(int argc,char** argv) {
    if(argc!=2) return 2;
    try {
        std::ios::sync_with_stdio(false);
        scidBaseT db;
        if(db.open("SCID5",FMODE_ReadOnly,argv[1])!=OK) throw std::runtime_error("SCID open failed");
        Sink sink;
        Game game;
        for(gamenumT i=0;i<db.numGames();++i) {
            const auto e=db.getIndexEntry(i);
            if(!e->isChessStd()) throw std::runtime_error("capacity scope: standard chess only");
            if(db.getGame(*e,game)!=OK) throw std::runtime_error("game decode failed at "+std::to_string(i));
            sink.bytes.clear();
            sink.byte('G'); sink.number(i);
            sink.header(*e,db.tagRoster(*e));
            char fen[256]{};
            sink.byte('S');
            sink.text(game.HasNonStandardStart(fen)?std::string_view(fen):std::string_view("standard"));
            auto tags=game.GetExtraTags();
            std::sort(tags.begin(),tags.end());
            // Same structural exclusions as compare.py: their typed facts
            // and initial position are compared separately.
            for (const auto& [k,v]:tags) {
                if (k=="FEN" || k=="SetUp" || k=="Setup" || k=="Variant") continue;
                sink.byte('T'); sink.text(k); sink.text(v);
            }
            sink.byte('L'); sink.line(game.movetree(),true); sink.byte('Z');
            std::cout.write(sink.bytes.data(),sink.bytes.size());
            if(!std::cout) throw std::runtime_error("stream write");
            if((i+1)%100000==0) std::cerr<<"official native records: "<<i+1<<std::endl;
        }
        std::cout.flush();
        if(!std::cout) throw std::runtime_error("stream flush");
        std::cerr<<"complete records="<<db.numGames()<<" moves="<<sink.moves
                 <<" comments="<<sink.comments<<" nags="<<sink.nags<<" variations="<<sink.variations<<std::endl;
        db.Close();
    } catch(const std::exception& e) {std::cerr<<e.what()<<'\n'; return 1;}
}
