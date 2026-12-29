// SPDX-License-Identifier: MIT
// External benchmark driver. Built only inside the official SCID source
// checkout. Uses admitted public API calls from ForcePly's earlier
// research/current-driver-bench/external/scid.cpp; no source copied from SCID.
#ifdef main
#undef main
#endif
#include "scidbase.h"
#include "searchpos.h"
errorT search_index(const scidBaseT*, HFilter&, int, const char**, const Progress&);
#include <chrono>
#include <iostream>
#include <fstream>
#include <stdexcept>
#include <vector>
#include <map>
#include <string>
#include <algorithm>
using Clock=std::chrono::steady_clock;
static auto ns(Clock::time_point t){return std::chrono::duration_cast<std::chrono::nanoseconds>(Clock::now()-t).count();}
static void check(bool ok,const char* msg){if(!ok) throw std::runtime_error(msg);}
static const char* labels[]={"all","event","elo2500","root","e4","sicilian"};
static const char* fens[]={
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1",
    "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq - 0 2"};
struct Output{
 size_t count=0;
 std::vector<gamenumT> ids;
 std::map<std::string,uint64_t> cont;
 bool operator==(const Output& b) const{return count==b.count&&ids==b.ids&&cont==b.cont;}
};
void populate(scidBaseT& db,HFilter& f,int kind,const std::string& event){
 if(kind==1){
   std::string quoted="\""+event+"\"";
   const char* args[]={"-event",quoted.c_str()};
   check(search_index(&db,f,2,args,Progress{})==OK,"event filter");
 }else if(kind>=3){
   Position p;check(p.ReadFromFEN(fens[kind-3])==OK,"fen");
   SearchPos search(p);check(search.setFilter(db,f,Progress{}),"position search");
 }
}
Output output(scidBaseT& db,HFilter& f,int kind,bool opening,std::ostream* full=nullptr){
 Output out;
 if(kind==2){
    // Documented public index accessor, not a claim that a hand-written
    // metadata loop is SCID's best possible native criteria search.
    for(gamenumT i=0;i<db.numGames();++i) if(db.getIndexEntry(i)->GetWhiteElo()>=2500){
      ++out.count;if(out.ids.size()<25)out.ids.push_back(i+1);if(full)*full<<i+1<<'\n';
    }
 }else{
    out.count=f.size();
    if(full){ for(auto i:f){if(out.ids.size()<25)out.ids.push_back(i+1);*full<<i+1<<'\n';} }
    else for(auto i:f){if(out.ids.size()==25)break;out.ids.push_back(i+1);}
 }
 if(opening){
    for(const auto& row:db.getTreeStat(f)){
       const FullMove& m=row.move;
       std::string uci;
       if(m.getFrom()==m.getTo()) uci="(end)";
       else{
         uci+=square_FyleChar(m.getFrom());uci+=square_RankChar(m.getFrom());
         uci+=m.isCastle()?(m.getTo()>m.getFrom()?'g':'c'):square_FyleChar(m.getTo());
         uci+=square_RankChar(m.getTo());
         if(m.isPromo()){constexpr char promotion[]="  qrbn ";uci+=promotion[m.getPromo()];}
       }
       out.cont[uci]+=row.freq[0];
    }
 }
 return out;
}
static void quote(const std::string& s){std::cout<<'\"';for(char c:s){if(c=='\"'||c=='\\')std::cout<<'\\';std::cout<<c;}std::cout<<'\"';}
static void render(const Output& o,bool opening){
 std::cout<<"{\"count\":"<<o.count<<",\"ids\":[";
 for(size_t i=0;i<o.ids.size();++i){if(i)std::cout<<',';std::cout<<o.ids[i];}
 std::cout<<"]";
 if(opening){std::cout<<",\"continuations\":{";bool first=true;for(auto& [k,v]:o.cont){if(!first)std::cout<<',';first=false;quote(k);std::cout<<':'<<v;}std::cout<<"}";}
 std::cout<<"}";
}
template<class F> void samples(const std::string& label,F fn,size_t reps,bool opening,bool& first,long long prep=-1){
 auto t=Clock::now();auto expected=fn();auto first_ns=ns(t);
 if(!first)std::cout<<',';first=false;quote(label);std::cout<<":{\"output\":";render(expected,opening);std::cout<<",\"first_ns\":"<<first_ns;
 if(prep>=0)std::cout<<",\"preparation_ns\":"<<prep;
 std::cout<<",\"samples_ns\":[";
 for(size_t i=0;i<reps;++i){t=Clock::now();auto v=fn();auto elapsed=ns(t);check(v==expected,"unstable result");if(i)std::cout<<',';std::cout<<elapsed;}
 std::cout<<"]}";
}
int main(int argc,char**argv){
 try{
  if(argc!=6)return 2;
  std::string family=argv[1],path=argv[2],dir=argv[3],event=argv[4];const int reps=std::stoi(argv[5]);scidBaseT db;
  auto t=Clock::now();check(db.open(family,FMODE_ReadOnly,path.c_str())==OK,"open");auto open=ns(t);
  std::cout<<"{\"engine\":\"official-scid-5.2.202603\",\"open_ns\":"<<open<<",\"results\":{";bool first=true;
  for(int kind=0;kind<6;++kind){
    auto normal=[&](){Filter storage(db.numGames());HFilter f(&storage);populate(db,f,kind,event);return output(db,f,kind,false);};
    samples(labels[kind],normal,reps,false,first);
    Filter storage(db.numGames());HFilter f(&storage);t=Clock::now();populate(db,f,kind,event);auto prep=ns(t);
    std::ofstream full(dir+"/official-"+labels[kind]+".ids");
    check(bool(full),"open verification ids");auto observed=output(db,f,kind,false,&full);full.close();check(bool(full),"write ids");
    if(kind>=3){
      auto opening=[&](){Filter s(db.numGames());HFilter filter(&s);populate(db,filter,kind,event);return output(db,filter,kind,true);};
      samples(std::string("opening_")+labels[kind],opening,reps,true,first);
      auto cached=[&](){return output(db,f,kind,true);};
      samples(std::string("prepared_")+labels[kind],cached,reps,true,first,prep);
    }
  }
  std::cout<<"}}\n";db.Close();
 }catch(const std::exception&e){std::cerr<<e.what()<<'\n';return 1;}
}
