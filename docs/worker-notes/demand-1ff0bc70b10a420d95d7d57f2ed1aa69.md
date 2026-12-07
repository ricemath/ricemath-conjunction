I will read the verification requirements and existing evidence before changing the report.
I will rerun the open findings and available oracle checks within the assigned file scope.
I will update the grade and follow-ups from observed results, without changing library code.
I will run the focused tests and the repository gate with local temporary and cache folders.
The initial focused run passes six tests and reproduces F3 in the ignored quantile test; the approved oracle environment is available after default Python import fails.
The oracle replay reproduces all 60 stored rows, but its decimal parsing differs from exact binary inputs. Independent exact-input O/X checks show the three quantile outputs meet their spec bounds; F3 is a reference-validation defect, not proven library error. The full gate is running.
Added a read-only 34-row quantile audit and corrected F3's ignored-test explanation; normal signatures now compile all five APIs for both types. Focused tests and clippy pass; the gate has passed Rust std/no_std and C smoke checks and is checking Go.
Rechecking D4.16 found a separate contradiction between the shape spec's universal maxima-order property and its closed formulas. Added an ignored counterexample for F4; implementation code is unchanged. Remaining gaps will be assigned bounded follow-ups by module and binding.
- 2026-12-07T00:32:02Z launcher: no commit for 60 s; 304 s elapsed. Files changed so far: docs/worker-notes/demand-1ff0bc70b10a420d95d7d57f2ed1aa69.md, tests/sverif.rs, tools/sverif/fresh_points.py.
- 2026-12-07T00:34:02Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-1ff0bc70b10a420d95d7d57f2ed1aa69.md, tests/sverif.rs, tools/sverif/fresh_points.py.
The full gate passed Go race tests, wasm replay (5065 rows) and Python binding tests (147), then failed in the protected Perl gate command before MATLAB. I will verify whether this is an environment issue or literal gate corruption and record it without editing protected paths. The report and six bounded follow-up blocks are written.
The Perl stop is environmental: the launcher find shim emits truncation text into the NUL-separated list. Reproduced with mapfile; rerunning the unchanged gate with a process-local find function calling the system executable preserves the file list and all checks.
