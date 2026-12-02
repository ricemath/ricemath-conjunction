Will read the C ABI and gate rules, then add a C99 smoke program for all 37 exports.
Will verify layouts, valid results, full error codes, output markers, and caller-owned error details in both precisions.
Will add the requested gate step, try an altered header outside the checkout, and run the full project gate.
The launcher owns commits; check count and mutation outcome will be recorded here for its commit message.
- 2026-12-02T10:09:58Z launcher: no commit for 60 s; 93 s elapsed. Files changed so far: docs/worker-notes/demand-70de4cb74d004a06ae2ee182d1e0db2d.md.
Added the 383-line C99 test and the isolated gate step; release compilation and the first focused smoke run are in progress. Error checks snapshot the marked output bytes before each call.
Focused smoke passed 359 checks. The single temporary-header mutation (approach.speed double to float) compiled, then failed the speed range check with exit 1. The isolated no-cc gate branch printed its exact required skip message. Strict GCC analysis and the full gate are running.
The first full gate reached C lint and rejected test macro complexity, typed object-representation comparisons, and paired declarations. Reworked range checks and marker comparisons into small helpers without suppressions; detail byte equality still uses memcmp through void pointers.
Clang-tidy now exits 0. The smoke file is 387 lines and calls all 37 header exports. The second full gate is running, including strict GCC, sanitizers, Rust consumers, and header language checks; no ABI implementation or generated header change was needed.
The second gate passed C lint (strict GCC analysis, C11/C++11 headers, ASan/UBSan, clang-tidy and cppcheck) and the Rust workspace tests. It is progressing through no_std and documentation checks.
Final: nice -n 10 tools/gate.sh exited 0 with last line GATE GREEN; all 359 smoke checks passed, timed at 0.0020 seconds. No named function changed or was removed; no fixture or ABI implementation changed.
Commit-message evidence: add C99 smoke test for all 37 exports (359 checks); altered temporary header with approach.speed changed to float compiled successfully, then failed the speed check and exited 1; no-cc branch produced the required SKIPPED message. The launcher performs the commit.
