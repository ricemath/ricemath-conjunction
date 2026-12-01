Implement the normal upper tail and inverse normal functions within the authorized file set.
Write failing Rust tests first, then generate independent oracle data.
Use bounded Halley iteration and preserve the existing API and protected files.
Run focused tests and the declared project gate before handoff.
Added reference replay and inverse-property tests first; checking the expected missing-API failure.
Confirmed missing-API test failure. Added bounded Halley inversion, independent O/S/X generator, and spec.
Focused tests pass; fixed f32 subnormal comparison and addressed first gate lint findings. Next run the full gate.
Full tools/gate.sh passed with final line GATE GREEN: lint, std/no_std tests, doctests, documentation, and microcontroller build.
Final review confirms protected files equal base f2b1be1; all requested functions, generated references, tests, and spec are complete.
