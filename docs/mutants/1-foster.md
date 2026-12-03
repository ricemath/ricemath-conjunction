Mutants not caught before this row: 31; killed by this row: 29 (by reasoning, not re-run); listed as equivalent: 2.

| Location | Mutation | Why it is equal |
|---|---|---|
| `Disk::break_points`, `if j < 0` | `<` to `<=` | Only `j = 0` differs, and then `magnitude` is zero, so `offset` is `-0.0` or `0.0` and `xp + offset * s1` has the same bits. |
| `Disk::break_points`, `x < T::ONE` | `<` to `<=` | An argument of exactly 1 adds `asin(1)`, which is `pi/2`, the value that already fills the unused slots of the array, so the sorted array has the same bits. |

Tests: `foster::tests` in `src/foster.rs` (a `#[cfg(test)]` module, because every function named by the mutants except `pc_foster` is private).

The cargo-mutants run of step 1 and step 6 was not made in this session (the tool call needed an approval that was not available). Run it once to confirm the counts.
