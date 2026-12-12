# P27 final architectural evidence

Immutable diagnostic 9ef3e27cf2aef126f4e6bef62ee106105808eecc; hosted 48782659958 all tiers passed. Raw receipts and SHA manifests in phase2-measurements. 7/5/3 randomized pairs in opened warm session; exact typed stats, rows, totals and cursor equality to ordinary operations; independent physical/owned oracle gates. No general external explorer equivalence claim.

## Interactive cost, resources and break-even

| Tier | Workload | Matches | Prepare ms | Drop ms | Ordinary total ms | Prepared total ms | Speedup | Row capacity B | Median savings after stats only / stats+page ms |
|---:|---|---:|---:|---:|---:|---:|---:|---:|---|
| 25000 | dense-root | 25000 | 161.885696 | 0.000160 | 808.587280 | 163.886057 | 4.934x | 400000 | -0.399239 / 160.814492 |
| 25000 | sparse-opening | 214 | 162.699317 | 0.000070 | 826.831779 | 162.754263 | 5.080x | 4096 | 0.171923 / 164.633852 |
| 25000 | sparse-player | 54 | 2.326862 | 0.000070 | 12.012394 | 2.341251 | 5.131x | 1024 | -0.071445 / 2.203489 |
| 100000 | dense-root | 100000 | 449.923639 | 0.000172 | 2257.462828 | 455.873030 | 4.952x | 1600000 | -0.763430 / 449.836563 |
| 100000 | sparse-opening | 936 | 459.948533 | 0.000082 | 2306.463017 | 460.081269 | 5.013x | 16384 | -0.163560 / 457.752144 |
| 100000 | sparse-player | 55 | 5.828975 | 0.000103 | 29.851556 | 5.845986 | 5.106x | 1024 | -0.002556 / 5.851550 |
| 1000000 | dense-root | 1000000 | 4277.749976 | 0.000261 | 19460.621570 | 4323.323699 | 4.501x | 16000000 | -357.554007 / 3538.974009 |
| 1000000 | sparse-opening | 9027 | 4225.760092 | 0.000311 | 19809.561625 | 4227.144495 | 4.686x | 262144 | -340.873099 / 3640.629785 |
| 1000000 | sparse-player | 133 | 51.781536 | 0.000070 | 257.870117 | 51.817699 | 4.976x | 4096 | 0.056555 / 53.025910 |

## Per-operation medians (ms)

First-request prepared column includes preparation, excludes disposal; subsequent prepared column excludes preparation. Prefix and total above include disposal. Each median is calculated from actual samples, not a sum of medians. Count is shown separately and excluded from interactive sequence because stats already includes total.

| Tier | Workload | Operation | Ordinary | Subsequent prepared | First prepared incl build |
|---:|---|---|---:|---:|---:|
| 25000 | dense-root | count | 160.669860 | 0.000070 | 161.885817 |
| 25000 | dense-root | statistics | 161.859256 | 0.638750 | 162.533263 |
| 25000 | dense-root | ranked-page-1 | 161.802190 | 0.321605 | 162.207301 |
| 25000 | dense-root | ranked-page-2 | 161.396026 | 0.335020 | 162.221938 |
| 25000 | dense-root | ranked-page-3 | 161.230595 | 0.327405 | 162.212120 |
| 25000 | dense-root | date-page | 161.935129 | 0.368052 | 162.253277 |
| 25000 | dense-root | id-page | 0.251723 | 0.000742 | 161.886498 |
| 25000 | sparse-opening | count | 162.728225 | 0.000060 | 162.699367 |
| 25000 | sparse-opening | statistics | 163.351022 | 0.020328 | 162.721348 |
| 25000 | sparse-opening | ranked-page-1 | 162.903000 | 0.009077 | 162.714529 |
| 25000 | sparse-opening | ranked-page-2 | 162.554457 | 0.006933 | 162.707152 |
| 25000 | sparse-opening | ranked-page-3 | 162.683918 | 0.006562 | 162.706060 |
| 25000 | sparse-opening | date-page | 162.488832 | 0.005731 | 162.705128 |
| 25000 | sparse-opening | id-page | 11.068925 | 0.000742 | 162.700299 |
| 25000 | sparse-player | count | 2.290494 | 0.000050 | 2.326911 |
| 25000 | sparse-player | statistics | 2.274614 | 0.001894 | 2.328675 |
| 25000 | sparse-player | ranked-page-1 | 2.257241 | 0.003857 | 2.330730 |
| 25000 | sparse-player | ranked-page-2 | 2.248685 | 0.002916 | 2.329788 |
| 25000 | sparse-player | ranked-page-3 | 2.255719 | 0.002024 | 2.328866 |
| 25000 | sparse-player | date-page | 2.258223 | 0.003016 | 2.329728 |
| 25000 | sparse-player | id-page | 0.732951 | 0.000982 | 2.327724 |
| 100000 | dense-root | count | 448.539289 | 0.000034 | 449.923673 |
| 100000 | dense-root | statistics | 451.368007 | 2.274477 | 452.131309 |
| 100000 | dense-root | ranked-page-1 | 451.806742 | 1.110872 | 451.130388 |
| 100000 | dense-root | ranked-page-2 | 451.667570 | 0.834360 | 450.733180 |
| 100000 | dense-root | ranked-page-3 | 451.471514 | 0.801487 | 450.700912 |
| 100000 | dense-root | date-page | 450.237906 | 0.941869 | 450.870006 |
| 100000 | dense-root | id-page | 0.250728 | 0.001282 | 449.925302 |
| 100000 | sparse-opening | count | 459.348447 | 0.000046 | 459.948565 |
| 100000 | sparse-opening | statistics | 460.413392 | 0.077323 | 460.025856 |
| 100000 | sparse-opening | ranked-page-1 | 458.958270 | 0.017177 | 459.965186 |
| 100000 | sparse-opening | ranked-page-2 | 459.650093 | 0.013676 | 459.962043 |
| 100000 | sparse-opening | ranked-page-3 | 459.151734 | 0.013093 | 459.961626 |
| 100000 | sparse-opening | date-page | 459.568588 | 0.011303 | 459.959831 |
| 100000 | sparse-opening | id-page | 7.871610 | 0.000705 | 459.949318 |
| 100000 | sparse-player | count | 5.859795 | 0.000133 | 5.829120 |
| 100000 | sparse-player | statistics | 5.835071 | 0.002721 | 5.832235 |
| 100000 | sparse-player | ranked-page-1 | 5.866664 | 0.005961 | 5.834187 |
| 100000 | sparse-player | ranked-page-2 | 5.829632 | 0.002514 | 5.831675 |
| 100000 | sparse-player | ranked-page-3 | 5.828447 | 0.002029 | 5.830758 |
| 100000 | sparse-player | date-page | 5.830313 | 0.002482 | 5.831662 |
| 100000 | sparse-player | id-page | 0.660378 | 0.001256 | 5.830231 |
| 1000000 | dense-root | count | 3856.224774 | 0.000080 | 4277.750176 |
| 1000000 | dense-root | statistics | 3896.008094 | 16.241828 | 4293.991804 |
| 1000000 | dense-root | ranked-page-1 | 3880.699891 | 6.973639 | 4284.729205 |
| 1000000 | dense-root | ranked-page-2 | 3879.614694 | 7.078696 | 4284.779029 |
| 1000000 | dense-root | ranked-page-3 | 3868.633975 | 7.071996 | 4284.805669 |
| 1000000 | dense-root | date-page | 3888.085970 | 8.265216 | 4286.015192 |
| 1000000 | dense-root | id-page | 0.159629 | 0.002333 | 4277.752390 |
| 1000000 | sparse-opening | count | 3906.575039 | 0.000080 | 4225.760172 |
| 1000000 | sparse-opening | statistics | 3907.133550 | 0.846969 | 4226.598317 |
| 1000000 | sparse-opening | ranked-page-1 | 3961.444925 | 0.139298 | 4225.904318 |
| 1000000 | sparse-opening | ranked-page-2 | 3998.188100 | 0.132388 | 4225.892480 |
| 1000000 | sparse-opening | ranked-page-3 | 3959.699820 | 0.125388 | 4225.885480 |
| 1000000 | sparse-opening | date-page | 3943.211632 | 0.145278 | 4225.902736 |
| 1000000 | sparse-opening | id-page | 6.514814 | 0.001222 | 4225.761314 |
| 1000000 | sparse-player | count | 50.276864 | 0.000060 | 51.781606 |
| 1000000 | sparse-player | statistics | 52.471699 | 0.013029 | 51.794565 |
| 1000000 | sparse-player | ranked-page-1 | 51.342018 | 0.009895 | 51.791290 |
| 1000000 | sparse-player | ranked-page-2 | 51.808837 | 0.004276 | 51.785962 |
| 1000000 | sparse-player | ranked-page-3 | 50.275481 | 0.003706 | 51.785242 |
| 1000000 | sparse-player | date-page | 51.667536 | 0.004646 | 51.785852 |
| 1000000 | sparse-player | id-page | 0.611816 | 0.001212 | 51.782398 |

## Resource interpretation and limits

- 25000: whole diagnostic process ['Maximum resident set size (kbytes): 7336']; not per-operation peak or incremental retained RSS. Dense prepared before/after RSS samples (KiB) [7084, 7480, 7480, 7480, 7480, 7480, 7480] / [7480, 7480, 7480, 7480, 7480, 7480, 7480].
- 100000: whole diagnostic process ['Maximum resident set size (kbytes): 15836']; not per-operation peak or incremental retained RSS. Dense prepared before/after RSS samples (KiB) [14204, 15764, 15764, 15764, 15764] / [15764, 15764, 15764, 15764, 15764].
- 1000000: whole diagnostic process ['Maximum resident set size (kbytes): 116056']; not per-operation peak or incremental retained RSS. Dense prepared before/after RSS samples (KiB) [100516, 116144, 116144] / [116144, 116144, 116144].

16-byte ExplorerRow; explicit 32 MiB retained row capacity limit, not a complete resource contract. Allocator reuse causes later RSS deltas to be zero; /proc and time receipts can disagree slightly and neither gives precise allocation attribution. No per-operation peak or allocation counter claim. First-request cost includes actual build, not database open. No device-cold claim. Three 1M pairs are exploratory, no robust p95 claim (JSON includes empirical min/max/p95). Repeated aggregate and rank work still uses metadata; not a fully pre-ranked cache. Median paired cumulative savings positive by second meaningful request in every cell; sparse 25K opening and 1M player first request slightly favorable, too small to establish one-request benefit. Single count-free ID page can be far cheaper ordinary. Preparation is session-scoped and cannot escape Database::read; separate owned snapshot-bound capability and complete retained/working admission require upstream cross-driver review. 1M dense prep+stats 4293.991804 ms vs ordinary 3896.008094 ms. No provisional API in candidate.

## Ordinary-path gate isolation

48782658989 both rich/25K exact fingerprints on experimental revision. Rich Elo B/A +2.04% vs A2 +.87%; dense -.2358%, not independently reproduced adverse across tiers. No waiver or attribution to preparation algorithm; it is unprepared-path timing on a distinct experimental binary, not the production acceptance candidate. Preserve samples; do not require this experimental patch to qualify now. Candidate has no E16 production code. New exact candidate A/A2/B gate independently tests unchanged runtime.
