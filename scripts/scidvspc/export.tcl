# Original headless oracle harness for the public Tcl commands of Scid vs. PC.
proc progressCallBack {args} {return}
proc run {} {
    global argv
    lassign $argv input output expected
    sc_base open -fast -readonly [file rootname $input]
    set n [sc_base numGames]
    if {$n != $expected} {error "unexpected native record count: $n"}
    set out [open $output w]
    fconfigure $out -encoding utf-8 -translation lf
    for {set i 1} {$i <= $n} {incr i} {
        sc_game load $i
        puts $out [sc_game pgn -tags 1 -comments 1 -var 1 -symbols 0 -width 99999]
        puts $out ""
    }
    close $out
    sc_base close
    puts $n
}
if {[catch {run} err opts]} {
    puts stderr [dict get $opts -errorinfo]
    exit 1
}
exit 0
