I will inspect the current Ada normal and Foster changes and the repository rules.
I will reduce the counted change to the 400-line budget through reuse and simpler tests.
I will preserve the public API, fixture coverage, and Rust behavior.
I will run the focused Ada tests and the configured project gate.
Baseline AUnit passed all 22 cases. I found duplicated replay code; I will reuse it and restore tracked build artifacts before finishing.
I consolidated normal, Foster, Gauss2, Alfano, and Chan replay into the existing AUnit harness; properties remain in their module suites.
I reused the existing AUnit suite for all Gaussian probability properties and exposed one shared checked-result constructor to remove the duplicate in Foster.
The consolidated replay passes fixture comparisons in both precisions. I am checking formatting and exact fixture counts before the full gate.
All 19 consolidated AUnit cases pass. Shared quantile inversion now handles both tails; the full configured gate is running.
I restored exact replay counts and the original density-scaled quantile round-trip bound; all target fixture rows remain selected.
- 2026-12-15T04:18:03Z launcher: no commit for 60 s; 460 s elapsed. Files changed so far: ada/obj/ricemath_conjunction-alfano.ali, ada/obj/ricemath_conjunction-alfano.o, ada/obj/ricemath_conjunction-chan.o, ada/obj/ricemath_conjunction-float_ops.o, ada/obj/ricemath_conjunction-gauss2.o, ada/obj/ricemath_conjunction-support.o, ada/obj/ricemath_conjunction.o, ada/src/ricemath_conjunction-foster.adb, ada/src/ricemath_conjunction-foster.ads, ada/src/ricemath_conjunction-gauss2.adb, ada/src/ricemath_conjunction-normal.adb, ada/src/ricemath_conjunction-normal.ads.
The merged quantile wrapper exposed a GNAT validity check on NaN before the domain check; I moved IEEE validity suppression to the Normal body and kept explicit checks. Replay helpers are now each under 80 lines.
The gate passed Ada and reached WebAssembly, then npm hit its default read-only cache. I will rerun with npm cache in target as well; the source and test net change is below 400 lines.
All 19 AUnit cases pass in 0.04 seconds. I restored generated artifacts to the dependency revision; formatting and whitespace checks pass.
The git output shim truncated artifact blobs during restoration. I restored exact blobs with the system git read command; generated paths now match the dependency revision.
The exact diff is 737 added source/test lines and 365 removed, for 372 net; notes add 15 lines. The gross additions still exceed 400, so the bloat finding remains unresolved if it counts additions.
I will report the unresolved gross-line budget rather than claim that net growth satisfies the post-check. The final gate is still running.
The gate has passed Rust, Go, SPARK proof, WebAssembly, Python, and Perl. MATLAB tests are in progress; no code changes remain pending validation.
The gate has passed the Excel checks and is running the XLL checks. The 400-added-line budget remains open; gnatcheck is unavailable.
Final: tools/gate.sh exited 0 with GATE GREEN; 19 AUnit tests pass. The gross added-line budget still needs reduction (737 source/test additions, 372 net); this attempt is partial.
