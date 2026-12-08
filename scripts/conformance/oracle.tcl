# Original test harness: official SCID public Tcl interface, no linked code.
proc progressCallBack {args} {return}
proc run {} {
    global argv
    lassign $argv mode input output format
    if {$format eq ""} {set format SCID4}
    if {$format ni {SCID4 SCID5}} {error "unsupported oracle format"}
    if {$mode in {"create" "append"}} {
        set src [sc_base open PGN $input]
        if {$mode eq "create"} {
            set dst [sc_base create $format $output]
        } else {
            set dst [sc_base open $format $output]
        }
        if {[catch {sc_base copygames $src dbfilter $dst} err opts]} {
            puts stderr "SCID copygames failed: $err; source games=[sc_base numGames $src]; destination games=[sc_base numGames $dst]"
            puts stderr "errorCode=[dict get $opts -errorcode]"
            return -options $opts $err
        }
        puts [sc_base numGames $dst]
        sc_base close $dst
        sc_base close $src
    } elseif {$mode eq "export"} {
        set src [sc_base open $format $input]
        set out [open $output w]
        fconfigure $out -encoding utf-8 -translation lf
        set n [sc_base numGames $src]
        for {set i 1} {$i <= $n} {incr i} {
            sc_game load $i
            puts $out [sc_game pgn -tags 1 -comments 1 -variations 1 -symbols 0 -markCodes 0 -width 99999]
            puts $out ""
        }
        close $out
        sc_base close $src
        puts $n
    } else {error "unknown mode"}
}
if {[catch {run} err opts]} {
    puts stderr [dict get $opts -errorinfo]
    exit 1
}
exit 0
