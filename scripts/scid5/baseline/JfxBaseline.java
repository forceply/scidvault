// Original adapter for external GPL JFXChess, compiled only on hosted CI.
import org.asdfjkl.jfxchess.lib.*;
import java.nio.charset.StandardCharsets;
public class JfxBaseline {
    static long hash=0xcbf29ce484222325L, moves=0;
    static void b(int x){hash=(hash^(x&255))*1099511628211L;}
    static void n(long x){for(int i=0;i<8;i++){b((int)x);x>>>=8;}}
    static void text(String s){byte[] a=s.getBytes(StandardCharsets.UTF_8);n(a.length);for(byte x:a)b(x);}
    public static void main(String[] args)throws Exception{
        if(args.length!=2||!args[1].equals("mainline"))throw new IllegalArgumentException("scope");
        long t=System.nanoTime();
        Scid5ChessDatabase db=new Scid5ChessDatabase(args[0]);
        db.setIncludeDeleted(true);db.scanGames();
        var entries=db.getAllEntries();
        long open=System.nanoTime()-t;
        t=System.nanoTime();
        int i=0;
        for(var info:entries){
            b('G');n(i++);
            Game g=db.loadGame(info);
            GameNode node=g.getRootNode();
            while(node.hasChild()){
                node=node.getVariation(0);
                b('M');text(node.getMove().getUci().toLowerCase(java.util.Locale.ROOT));moves++;
            }
            b('Z');
        }
        long scan=System.nanoTime()-t;
        System.out.printf(java.util.Locale.ROOT,"{\"records\":%d,\"moves\":%d,\"comments\":0,\"nags\":0,\"variations\":0,\"digest\":\"%016x\",\"open_ns\":%d,\"scan_ns\":%d}%n",i,moves,hash,open,scan);
        db.close();
    }
}
