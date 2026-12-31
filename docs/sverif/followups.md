# Independent verification follow-ups (recheck 5)

Base commit dab6f64. Open finding: F1, grade B. No code is corrected in this recheck.

| Row | What is open | Proof that closes it |
|---|---|---|
| F1-a | D3.1: finite special values (signed zero, negatives, subnormal and finite extrema) for every argument of the 30 APIs | a generated matrix with O classification, and a test in tests/sverif.rs |
| F1-b | D3.2: output-overflow inventory and a public witness for each reachable output error | test in tests/sverif.rs |
| F1-c | D3.12, D3.19, D3.20, D4.18: all-API cross-precision extreme, determinant and unit-transform coverage | tests in tests/sverif.rs |
| F1-d | D5.1, D5.15, D5.19: binding inventory and independent O/S/X route for cgo, C, wasm, Python | tests in the binding folders |
| L1 | D1.17 (limit): upstream coverage inventory needs sources that AGENTS.md section 1 does not allow | none possible; keeps grade B |

Closed in this recheck: F2, F3, F4, F5, D3.18, D5.14.
