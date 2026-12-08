# Folded exact-name lookup

The 100k header-page diagnostic at 30ed48b exposed an event first-page
regression: 9.995 us native vs 5.318 us generic, despite substantially
faster event count. The native query was resolving text against every
name before retrieving postings. A budgeted session-local compact sorted
folded-name arena now resolves exact text with a binary search, using
ChessDB's canonical fold. Ambiguous and undecodable inventories retain
the existing conservative fallback.

Local 1,339-record diagnostic: event first page 0.801 us (previous
unpaired observation 64.073 us), event count 0.720 us (previous 63.515 us).
New reference samples were 168.645 us and 167.311 us respectively.
These are diagnostic, not a paired revision qualification. The benchmark
now reports total retained accelerator bytes and construction time;
larger hosted requalification is required.
