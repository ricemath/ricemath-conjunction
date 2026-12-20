Release metadata still shows 0.1.1 and the root publish guard remains, so this task needs changes.
Apply only the enumerated release metadata and documentation edits, preserving historical versions.
First prove the new README release assertion fails, then apply the release updates and run focused checks.
Run the repository gate offline; retain all unrelated branch content and report its actual result.
README release-order test failed for the missing 0.1.2 note; applied enumerated release edits and strengthened the existing order assertion to use the new release.
Focused README tests pass (7/7), and Python/root version consistency plus its self-test pass; full gate and Rust workspace tests are running.
The existing gate also requires Ada metadata to match Rust, but both Ada version declarations are 0.1.1 and outside the enumerated task scope; checking the gate before resolving this scope conflict.
Rust workspace tests and doctests pass; metadata assertions confirm 0.1.2, removal of only the root publish guard, and preservation of other guards. Gate prerequisites (123 tests), fixture integrity, specs, function docs, pages, and formatting have passed so far.
Clippy and lint standard v1 passed with zero baseline exceptions; C, JavaScript, Python, and shell lint steps passed. Gate is continuing through the runtime and cross-build checks.
Gate SIMD tests passed on x86_64 AVX2 and ARM64 NEON under QEMU (three tests each); the validation report matches the committed report. No unrelated implementation changes were made.
First gate stopped at Go staticcheck because its default cache is read-only; Rust std/no_std tests, SIMD, docs, microcontroller builds, C smoke (420 checks), and C examples passed. Rerunning with XDG_CACHE_HOME inside target/ to resolve the environment failure without editing gate logic.
Second gate run uses a writable cache; awaiting its outcome while retaining the enumerated release-only changes.
The writable-cache gate rerun has again passed Rust and C checks and is processing Go static analysis; no additional source changes are needed for the cache workaround.
Go static analysis reports zero issues and Go race tests/benchmarks pass; cross-builds are running. Recorded the owner scope question about the two protected Ada version declarations in the requested NEEDS_OWNER.json format.
Waiting for the gate to finish Go cross-builds and reach the known Ada version-consistency check; protected Ada files remain unchanged.
Final: writable-cache gate passed Go lint, race tests, cross-builds, standalone module tests, and Ada build, then exited 1: gate: ERROR: ada/alire.toml version differs from Cargo.toml. GATE GREEN was not reached. All requested release edits are present; completion requires owner-authorized Ada version alignment and a green gate. No protected Ada files were changed.
