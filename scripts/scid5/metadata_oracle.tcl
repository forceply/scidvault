# Exercise the independent producer through its public Tcl API.
proc progressCallBack {args} {return}
proc run {} {
    global argv
    lassign $argv mode input
    set db [sc_base open SCID5 $input]
    if {$mode eq "set"} {
        sc_base extra $db description first
        sc_base extra $db type 7
        sc_base extra $db description second
        sc_base extra $db flag1 tactics
        sc_base extra $db description ""
        sc_base gameflag $db 2 set D
    } elseif {$mode eq "read"} {
        foreach {key value} [sc_base extra $db] {
            puts [join [list L $key [binary encode hex [encoding convertto utf-8 $value]]] "\t"]
        }
        for {set i 1} {$i <= [sc_base numGames $db]} {incr i} {
            puts [join [list F [expr {$i - 1}] [sc_base gameflag $db $i get D]] "\t"]
        }
    } else {error "unknown metadata oracle mode"}
    sc_base close $db
}
if {[catch {run} err opts]} {
    puts stderr [dict get $opts -errorinfo]
    exit 1
}
exit 0
