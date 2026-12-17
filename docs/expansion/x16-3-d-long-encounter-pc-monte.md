# x16: 3-D / long-encounter Pc and Monte Carlo Pc

Status on 2026-12-15: **both left out**. No source file changed.

## Search (src/)

`grep -rniE "monte|long_enc|nonlinear|three-dim|3-D" src` finds no function. The Pc functions in `src/`
(`foster`, `chan`, `alfano`, `square`, `pc_shape`, `pc_dilution`) are all the two-dimensional short-encounter Pc.

## Function list

| Function | Result | Reason |
|---|---|---|
| 3-D Pc | left out | Recorded decision, see below. |
| Long-encounter Pc (relative path not straight, time integral) | left out | Recorded decision, see below. |
| Monte Carlo Pc | left out | Recorded decision, see below. A Monte Carlo also needs a random number source; the crate has none and allows only `libm`. |

No public function is built, so there are no signatures to list.

## Evidence

- `PLAN.md` line 37-38 (adjustment 2, 2026-12-01): "The probability is the two-dimensional short-encounter Pc.
  No three-dimensional or long-encounter Pc, no Monte Carlo."
- `PLAN.md` line 51-53: these are listed under "Later, not in 0.1".
- `AGENTS.md` section 3.1: a function row edits only its own module, test and spec files, and adds nothing to
  `src/lib.rs`, `Cargo.toml`, `tools/` or `tests/common/`. A new module needs a `lib.rs` line.
- `AGENTS.md` section 2.1-2.2: fixtures come only from `tools/oracle/gen_fixtures.py`, and a row may not change
  `tools/` or `tests/fixtures/`. The independent reference values for a new Pc therefore cannot be made in this row.
- `AGENTS.md` section 1.2-1.3: no code of another conjunction tool is read or written from memory.

## What the owner must do to build them

1. Change the `PLAN.md` decision (owner only), and add a row for each function.
2. Add oracle definitions in `tools/oracle/formulas.py` (mpmath quadrature of the 3-D / time-integrated Pc;
   a seeded Monte Carlo with a stated sample count and error bound) and regenerate the fixtures.
3. Add the module lines to `src/lib.rs` and a source row to `PROVENANCE.md` for each paper used.
4. Choose a PRNG (own small generator, no new dependency) and decide on `no_std` without allocation.

## C ABI and wasm/TypeScript

Nothing is built in Rust for this part, so `capi/` and `wasm/` get no 3-D, long-encounter or Monte Carlo Pc export.

## Python (ctypes and pyo3)

Nothing is built in Rust for this part, so `python/` gets no 3-D, long-encounter or Monte Carlo Pc binding.

## Ada and Perl

Nothing is built in Rust for this part, so `ada/` and `perl/` get no 3-D, long-encounter or Monte Carlo Pc function.

## Go (go/)

Nothing is built in Rust for this part, so `go/` gets no 3-D, long-encounter or Monte Carlo Pc function.

## MATLAB/Octave and Excel (matlab/, excel/, excel-xll/)

Nothing is built in Rust for this part, so `matlab/`, `excel/` and `excel-xll/` get no 3-D, long-encounter or Monte Carlo Pc function.
