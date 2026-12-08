// Isolated external C API adapter. Native owned game + cursor traversal.
#include <scid/scid.h>
#include <chrono>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <stdexcept>
#include <string_view>
using Clock=std::chrono::steady_clock;
static uint64_t ns(Clock::time_point t){return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();}
static void check(scid_error e){if(e!=SCID_OK)throw std::runtime_error("libscid error "+std::to_string(e));}
struct Hash{
    uint64_t h=14695981039346656037ull;
    void byte(unsigned char b){h=(h^b)*1099511628211ull;}
    void number(uint64_t x){for(int j=0;j<8;++j){byte(x&255);x>>=8;}}
    void text(std::string_view s){number(s.size());for(unsigned char b:s)byte(b);}
};
int main(int argc,char** argv){
    if(argc!=3||std::string_view(argv[2])!="mainline")return 2;
    try{
        auto t=Clock::now();
        scid_database* db=nullptr;
        check(scid_database_open_scid5_read_only(argv[1],nullptr,nullptr,nullptr,nullptr,&db));
        size_t count=0;
        check(scid_database_game_count_get(db,&count));
        auto open=ns(t);
        t=Clock::now();Hash hash;uint64_t moves=0;
        for(size_t i=0;i<count;++i){
            hash.byte('G');hash.number(i);
            scid_game* game=nullptr;
            size_t flags_size=0;
            check(scid_database_game_get(db,i,&game,nullptr,0,&flags_size));
            scid_game_cursor* cur=nullptr;
            check(scid_game_cursor_create(game,&cur));
            for(;;){
                int at_end=0;
                check(scid_game_cursor_is_game_end(cur,&at_end));
                if(at_end)break;
                scid_movespec move{};
                check(scid_game_cursor_next_movespec_get(cur,&move));
                char uci[8]{};size_t len=0;
                check(scid_movespec_to_uci(move,uci,sizeof(uci),&len));
                hash.byte('M');hash.text(std::string_view(uci,len));++moves;
                int moved=0;scid_game_cursor* next=nullptr;
                check(scid_game_cursor_next(cur,&moved,&next));
                if(!moved)throw std::runtime_error("cursor failed to move");
                scid_game_cursor_free(cur);cur=next;
            }
            scid_game_cursor_free(cur);scid_game_free(game);
            hash.byte('Z');
        }
        auto scan=ns(t);
        std::cout<<"{\"records\":"<<count<<",\"moves\":"<<moves<<",\"comments\":0,\"nags\":0,\"variations\":0,\"digest\":\""<<std::hex<<std::setw(16)<<std::setfill('0')<<hash.h<<"\",\"open_ns\":"<<std::dec<<open<<",\"scan_ns\":"<<scan<<"}\n";
        scid_database_free(db);
    }catch(const std::exception& e){std::cerr<<e.what()<<'\n';return 1;}
}
