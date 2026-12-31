# WebAssembly module and JavaScript wrapper

The crate `wasm/` (`ricemath-conjunction-wasm`) builds a WebAssembly module with a plain
C ABI. It has no import and no wasm-bindgen. It calls the core crate directly and uses the error codes and
the detail struct of the C library (`capi/`, see `docs/c-api.md`). Lengths use L and times use t.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | module `wasm/`, 31 function calls, this document | done |
| 2 | JavaScript wrapper | done |
| 3 | gate step: types check and fixture replay | done |
| 4 | document and example | done |

## Install from npm

Install the package from npm:

```sh
npm install @ricemath/conjunction
```

If the registry does not have this version, build it from the source:

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/conjunction.

## Build

From the repository root, build the private module with the installed Rust target. Installing the target
is an owner step, performed separately when needed:

```sh
rustup target add wasm32-unknown-unknown
```

Build offline with the locked dependencies:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-conjunction-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm`.
The gate also copies it to `target/wasm/ricemath_conjunction_wasm.wasm`.

## Use from Node

Use Node 22 and the ES module wrapper directly from this checkout; no package install is needed.
`load` accepts module bytes or a compiled `WebAssembly.Module`, so read the file before calling it:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/conjunction.js';

const m = await load(readFileSync(
  'target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm',
));
console.log(m.f64.normalInterval(-1, 1));
```

Choose `m.f64` or `m.f32` for each call. Named members accept the records described below and return
numbers, arrays, or frozen records. Catch `ConjunctionError` to inspect `status`, `code`, `input`, and
`reason`; the runnable example below shows this.

## Rules

- Use one module instance per thread and serialize calls to it. Argument, result, and error storage
  belongs to that instance; calls are not re-entrant.
- The module import list is empty: `WebAssembly.Module.imports(module)` returns `[]`. The wrapper
  instantiates it with `{}` and requires no WASI, wasm-bindgen, network, or host math imports.
- JavaScript numbers and ABI lists are f64. The `f32` members round every input to f32 with round to
  nearest, ties to even, and return exact f32 results represented as JavaScript numbers.
- An argument list holds at most 16,777,216 values. A larger list gives `bad_call` (status 100).
  Wrong argument counts and unknown function names also give `bad_call`.
- A panic traps and appears in JavaScript as `WebAssembly.RuntimeError`; it is not a
  `ConjunctionError`. Core input and numerical errors use the status and detail fields instead.

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-conjunction-wasm`.
All addresses are `u32` offsets in the module memory. All values of the lists are `f64` (8 bytes).

Exports:

| Export | Meaning |
| --- | --- |
| `rm_conjunction_wasm_args(count) -> u32` | make room for `count` values, set them to 0, return the address (0 if `count` is above 16777216) |
| `rm_conjunction_wasm_call(function) -> i32` | call function number `function` in f64; return the status |
| `rm_conjunction_wasm_call_f32(function) -> i32` | the same, each argument rounded to f32 first (to nearest, ties to even); the result values are exact f32 values in f64 |
| `rm_conjunction_wasm_result_ptr() -> u32` | address of the result list of the last call |
| `rm_conjunction_wasm_result_len() -> u32` | number of result values (0 after a failure) |
| `rm_conjunction_wasm_error_ptr() -> u32` | address of the detail struct of the last call |
| `rm_conjunction_wasm_function_count() -> u32` | number of functions (30) |
| `rm_conjunction_wasm_function_name(function) -> u32` | address of the NUL-terminated name, 0 for an unknown number |
| `rm_conjunction_wasm_status_name(status) -> u32` | address of the NUL-terminated status name |
| `rm_conjunction_wasm_version() -> u32` | address of the NUL-terminated crate version |

Call order: `args(count)`, write the `count` values at the returned address, `call(function)`, then read
`result_len` values at `result_ptr`. A later `args` call or a later call can move the lists: read the
addresses again after each call. The state is per thread; the module is not re-entrant.

Record layout: the argument list is the arguments of the Rust function in order, flat. A `State` is 6
values (`r` x y z, `v` x y z), a `Cov3` is 6 (`xx xy xz yy yz zz`), an `Encounter` is 5
(`xm zm sxx sxz szz`), a 3-vector is 3 values. There is no slice argument. A result struct gives its
fields in field order; a `Frame` gives `x`, `y`, `z` (9 values); `State` gives `r` then `v`.

Status codes: 0 is success. A core error gives the C code of the C library (kind 1 invalid input, 2 no
value, 3 no convergence, plus 256 times the position of the named input; see `docs/c-api.md`). 100
(`bad_call`, `RM_CONJUNCTION_WASM_BAD_CALL`) is a wrong argument count, an unknown function number or a list
above 16777216 values; the result list is then empty. The detail struct has the layout of
`RmConjunctionErrorDetail` (208 bytes).

Function numbers: 0 to 16 follow the export lines of `capi/src/lib.rs`. Numbers 17 to 29 are core
functions that have no C export yet; they are in the order of the rows of this chain and call the Rust core
directly. A later C row adds the missing C exports at the end in the same order.

| No. | Function | JavaScript member | Arguments | Result |
| --- | --- | --- | --- | --- |
| 0 | `closest_approach` | `closestApproach` | s1 (6), s2 (6) | t, miss, speed |
| 1 | `encounter_frame` | `encounterFrame` | s1, s2 | frame (9) |
| 2 | `rtn_frame` | `rtnFrame` | s | frame (9) |
| 3 | `cov_rtn_to_inertial` | `covRtnToInertial` | s, c (6) | cov (6) |
| 4 | `cov_inertial_to_rtn` | `covInertialToRtn` | s, c | cov (6) |
| 5 | `encounter_plane` | `encounterPlane` | s1, s2, c1, c2 | encounter (5) |
| 6 | `principal_2d` | `principal2d` | sxx, sxy, syy | var_major, var_minor, angle |
| 7 | `mahalanobis_2d` | `mahalanobis2d` | e (5) | value |
| 8 | `pc_small_radius` | `pcSmallRadius` | e, r | value |
| 9 | `normal_interval` | `normalInterval` | lo, hi | value |
| 10 | `normal_centred` | `normalCentred` | centre, half | value |
| 11 | `pc_foster` | `pcFoster` | e, r | value |
| 12 | `pc_chan` | `pcChan` | e, r | value |
| 13 | `pc_equal_area_square` | `pcEqualAreaSquare` | e, r | value |
| 14 | `pc_max_small_radius` | `pcMaxSmallRadius` | e, r | pc, k |
| 15 | `apsis_gap` | `apsisGap` | a1, e1, a2, e2 | value |
| 16 | `encounter_duration` | `encounterDuration` | miss, speed, d | value |
| 17 | `pc_orientation_bounds` | `pcOrientationBounds` | e, r | 2 values |
| 18 | `pc_max_major_axis` | `pcMaxMajorAxis` | e, r | pc, k |
| 19 | `pc_max_orientation_scale` | `pcMaxOrientationScale` | e, r | pc, k |
| 20 | `pc_small_radius_scaled` | `pcSmallRadiusScaled` | e, r, k | value |
| 21 | `pc_dilution_scales` | `pcDilutionScales` | e, r, threshold | 2 values |
| 22 | `normal_upper_tail` | `normalUpperTail` | x | value |
| 23 | `normal_upper_quantile` | `normalUpperQuantile` | q | value |
| 24 | `normal_quantile` | `normalQuantile` | p | value |
| 25 | `ellipsoid_entry_exit` | `ellipsoidEntryExit` | dr (3), dv (3), axes (3) | 2 values |
| 26 | `ellipsoid_duration` | `ellipsoidDuration` | dr, dv, axes | value |
| 27 | `encounter_plane_rtn` | `encounterPlaneRtn` | s1, s2, c1_rtn, c2_rtn | encounter (5) |
| 28 | `relative_state_rtn` | `relativeStateRtn` | s1, s2 | state (6) |
| 29 | `miss_vector_rtn` | `missVectorRtn` | s1, s2 | 3 values |
| 30 | `pc_monte_carlo` | `pcMonteCarlo` | relative (6), covariance (36, row-major), r, alpha, normals (6 per sample) | hits, samples, pc, lo, hi (5 values) |

## JavaScript wrapper

The files are `wasm/js/conjunction.js` (ES module, JSDoc types, no import), `wasm/js/conjunction.d.ts`
(hand-written declarations) and `wasm/js/package.json` (`@ricemath/conjunction`). The wrapper
computes nothing: every number comes from the module.

Exports:

| Export | Meaning |
| --- | --- |
| `STATUS` | frozen object: the C kinds (`OK` 0 to `UNAVAILABLE` 7) and `BAD_CALL: 100` |
| `ConjunctionError` | error class with `status` (full code), `code` (status name), `input` (the `field` of the detail struct) and `reason` |
| `load(source)` | `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`; gives a promise of an object with exactly `version`, `exports`, `functionNames`, `f64`, `f32` |

A function number is found by its name in `functionNames`; the wrapper has no table of numbers. `f64` and
`f32` each have `call(name, args)` and one camelCase member per function. `call` takes a name and a
list of arguments (numbers, lists or records), gives the list of result values, and throws
`ConjunctionError` for a status other than 0. An unknown name throws status 100 and calls nothing. Views of
the memory are made again after each export call, because the memory can grow.

A member takes the arguments of the table of function numbers above, in order. A `State` is `{ r, v }`
(3-vectors), a `Cov3` is `{ xx, xy, xz, yy, yz, zz }`, an `Encounter` is `{ xm, zm, sxx, sxz, szz }`. A
member gives a number, a list, or a frozen object with the field names of the Rust struct (`closestApproach`
gives `{ t, miss, speed }`; a frame gives `{ x, y, z }`). The member name is the function name in camelCase
(`pc_foster` is `pcFoster`, `principal_2d` is `principal2d`); the member, function name, argument names and result kind are listed in one table in the source.
`Functions` in the declarations lists these 31 members and `call`, exactly the keys of either precision.

```js
import { readFileSync } from 'node:fs';
import { load, ConjunctionError } from './wasm/js/conjunction.js';

const m = await load(readFileSync('ricemath_conjunction_wasm.wasm'));
console.log(m.f64.normalQuantile(0.975));
try {
  m.f64.pcFoster({ xm: 1, zm: 1, sxx: 1, sxz: 0, szz: 1 }, -1);
} catch (e) {
  if (e instanceof ConjunctionError) console.log(e.status, e.code, e.input);
}
```

### Wrapper checks

From the repository root, build with the command above, then run these Node 22 checks. They compare
wrapper results with raw module calls and check errors and declaration parity; no package install is needed.

```sh
node --input-type=module <<'JS'
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, STATUS, ConjunctionError } from './wasm/js/conjunction.js';
const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm'));
for (const api of [m.f64, m.f32]) {
  assert.equal(api.normalInterval(-1, 1), api.call('normal_interval', [-1, 1])[0]);
  const p = api.principal2d(4, 0, 1);
  assert.deepEqual(Object.values(p), api.call('principal_2d', [4, 0, 1]));
  assert.ok(Object.isFrozen(p));
  assert.throws(() => api.normalQuantile(-1), e => e instanceof ConjunctionError &&
    e.status === 257 && e.code === 'invalid_input' && e.input === 'p' && !!e.reason);
  assert.throws(() => api.call('unknown', []), e => e instanceof ConjunctionError &&
    e.status === STATUS.BAD_CALL);
  m.exports.memory.grow(1);
  assert.equal(api.normalUpperTail(1), api.call('normal_upper_tail', [1])[0]);
}
const declarations = readFileSync('wasm/js/conjunction.d.ts', 'utf8');
const body = declarations.match(/export interface Functions \{([^}]+)\}/s)[1];
assert.deepEqual([...body.matchAll(/^  (\w+)\(/gm)].map(x => x[1]).sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32), Object.keys(m.f64));
console.log(m.f64.normalInterval(-1, 1), m.f64.principal2d(4, 0, 1));
console.log('PASS: calls, errors, declaration parity, both precisions, memory growth');
JS
nice -n 10 tools/gate.sh
```

## Numbers with an uncertainty

The plain call comes first and does not change: same signature, same errors, same return type, same
result bits. A call with records uses the same function name and also takes `{ value, stdDev }` records
mixed with numbers:

```js
const lo = { value: -1, stdDev: 0.01 };
const hi = { value: 1, stdDev: 0.02 };
m.f64.normalInterval(-1, 1);          // plain: 0.682689492137086
const r = m.f64.normalInterval(lo, hi); // r.value, r.stdDev, r.gradient
```

The wrapper looks for records only after the numeric path rejects an argument as not a number. The
module has one more export, `rm_conjunction_wasm_call_u(function)`: the argument list holds the values,
the deviations and optionally a row-major correlation matrix; the result holds, for each output, the value,
the deviation, a note kind (0 none, 1 near_limit, 2 unavailable), the position of the input of the note and
the full gradient.

- Records are independent, and plain numbers are exact (deviation 0). The deviation is in the unit of the input.
- For correlated inputs use `gradient` and compute the variance
  `sum of g[i] g[j] u[i] u[j] r[i][j]` over all pairs. The module export also takes the correlation
  matrix after the deviations.
- RiceMath `Uncertain` objects are rejected: their correlations would be lost.
- A near_limit result is complete and has a warning that names the input, in `warnings` and in
  `console.warn`. An output across a seam with a step of more than 0.01 of the deviation is `null` and is
  named in `unavailable`; a call with no available output throws `ConjunctionError` (`unavailable`, 7).
- Only the `f64` functions take records, for the functions listed in `docs/uncertainty-scope.md` that
  have a core propagation.
- The 12 geometry functions (`closestApproach`, `encounterFrame`, `rtnFrame`, `covRtnToInertial`,
  `covInertialToRtn`, `encounterPlane`, `encounterPlaneRtn`, `relativeStateRtn`, `missVectorRtn`,
  `mahalanobis2d`, `ellipsoidEntryExit`, `ellipsoidDuration`) take a state, a covariance or a 3-list of
  `{ value, stdDev }` records. `value` and `stdDev` are lists of the outputs (a frame has nine numbers) and
  `gradient` holds one Jacobian row for each output. These calls have no correlation input.

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. When Node or the Rust target `wasm32-unknown-unknown` is missing,
the WebAssembly step prints `SKIPPED:`. Otherwise it builds the release module, copies it to
`target/wasm/`, checks declaration names, and replays the native fixture results under Node.
No package install or network access is needed.

`wasm/examples/fixture_results.rs` includes all fourteen fixture files: `values`, `ellipsoid`,
`encounter_rtn`, `pc_dilution`, `pc_shape`, `quantile`, and `rtn`, each in f64 and f32.
It calls the native module dispatcher for every tabular row and every packed ellipsoid case.
It checks success or the fixture error kind and input name; a bad call fails the process.
There are currently 5,065 calls. Each call emits one tab-separated record:

```text
R<TAB>precision<TAB>function number<TAB>case<TAB>argument bits<TAB>result bits<TAB>status<TAB>field
END count
```

Arguments and results are space-separated, sixteen-digit hexadecimal f64 bit patterns. The f32
results are represented exactly as f64, as in the module ABI. An empty result list is an empty cell;
an empty error field is `-`. The case identifies the source file, line, and variant or packed cell.
The final `END` record counts calls, including error cases and repeated calls for result components.
This text format also supports other language binding replays.

`wasm/tests/replay.mjs` requires an empty module import list, loads it through `load`, and calls each
record through the precision's `call`. It compares full status codes, detail fields, and every result
bit, including NaN bits and signed zero. It rejects malformed records, duplicate cases, count
mismatches, and missing function numbers in either precision. It prints at most twenty differences
before failing. It also compares `normalInterval`, `principal2d`, and `pcMaxSmallRadius` with `call`
in both precisions. Success prints `wasm replay: 5065 fixture rows with equal bits`.

`wasm/tests/check-types.mjs` checks the JavaScript source value exports against the imported module
and the declaration value exports in both directions. It rejects default exports and export lists,
compares `Functions` members with both precision objects, and requires a private package without
dependencies. Success prints `types check:` with the export and member counts.
Both scripts accept the wasm path as their first argument; replay accepts the native TSV path second.
The defaults are `target/wasm/ricemath_conjunction_wasm.wasm` and `target/wasm/fixture_results.tsv`.

## Example

[`wasm/js/example.mjs`](../wasm/js/example.mjs) prints five members from different modules, including
an f32 call, then an invalid-radius error with its status, code, input, and reason. All printed numbers
come from the module. From the repository root, run it with the built module path:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm
```

The gate runs the same example against its copied module and compares every line with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
closestApproach: {"t":3,"miss":4,"speed":1}
principal2d: {"var_major":4,"var_minor":1,"angle":0}
normalInterval: 0.682689492137086
pcFoster: 0.04755089469812954
encounterDuration (f32): 4
error: 513 invalid_input r must be finite and greater than 0
```
