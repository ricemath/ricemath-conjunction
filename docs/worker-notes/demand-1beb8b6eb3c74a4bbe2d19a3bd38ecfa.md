Reduce the existing Go approach and encounter port to the enforced 400 added-line budget.
Read the repository plan and current implementation before choosing reusable helpers.
Preserve the public functions and fixture coverage; run focused Go checks and the declared gate.
Baseline focused race tests pass; reusing shared replay checking and assertion helpers to replace duplicated test plumbing.
Reduced the four Go files to 390 lines through shared finite-result validation and a unified fixture replay; omitted property ports per the task allowance.
All 3147 replay rows and the public-function parity check pass under the race detector; corrected a lint finding in fixture selection and starting the full gate with a writable lint cache.
The full gate passed Rust, C, fixture checks, formatting, and Go build/vet; staticcheck could not write its default cache, so rerunning with temporary tool caches.
Finished: gate exits zero with GATE GREEN; 390 Go lines plus 8 note lines. Omitted standalone property ports: approachProperties, approachFallback, rtnProperties, rtnEdges, TestEncounterPlaneProperties; all fixture and public-function parity replays remain.
