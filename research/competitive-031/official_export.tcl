# SPDX-License-Identifier: MIT
# Use the official public Tcl API, as in scripts/conformance/oracle.tcl.
proc progressCallBack {args} {return}
proc run {} {
    global argv
    lassign $argv family input output selection
    set start [clock microseconds]
    set src [sc_base open $family $input]
    set open_us [expr {[clock microseconds]-$start}]
    set all [sc_base numGames $src]
    set out [open $output w]
    fconfigure $out -encoding utf-8 -translation lf -buffersize 1048576
    set start [clock microseconds]
    set count 0
    if {$selection eq "all"} {
        for {set i 1} {$i <= $all} {incr i} {
            sc_game load $i
            puts $out [sc_game pgn -tags 1 -comments 1 -variations 1 -symbols 0 -markCodes 0 -width 99999]
            puts $out ""
            incr count
        }
    } else {
        foreach i [split $selection ,] {
            if {![string is integer -strict $i] || $i < 1 || $i > $all} {error "selection out of range"}
            sc_game load $i
            puts $out [sc_game pgn -tags 1 -comments 1 -variations 1 -symbols 0 -markCodes 0 -width 99999]
            puts $out ""
            incr count
        }
    }
    close $out
    set export_us [expr {[clock microseconds]-$start}]
    sc_base close $src
    puts [format {{"records":%d,"open_ns":%d,"export_and_flush_ns":%d,"bytes":%d}} $count [expr {$open_us*1000}] [expr {$export_us*1000}] [file size $output]]
}
if {[catch {run} err opts]} {puts stderr [dict get $opts -errorinfo];exit 1}
exit 0
