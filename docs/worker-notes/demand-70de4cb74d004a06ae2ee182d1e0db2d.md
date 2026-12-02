Will read the C ABI and gate rules, then add a C99 smoke program for all 37 exports.
Will verify layouts, valid results, full error codes, output markers, and caller-owned error details in both precisions.
Will add the requested gate step, try an altered header outside the checkout, and run the full project gate.
The launcher owns commits; check count and mutation outcome will be recorded here for its commit message.
- 2026-12-02T10:09:58Z launcher: no commit for 60 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-70de4cb74d004a06ae2ee182d1e0db2d.md.
Added the 383-line C99 test and the isolated gate step; release compilation and the first focused smoke run are in progress. Error checks snapshot the marked output bytes before each call.
