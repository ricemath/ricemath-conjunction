# @ricemath/conjunction

This package calculates the closest approach of two objects, the encounter frame and plane, and the probability of collision (Pc) in f64 and f32. Every number comes from the packaged `conjunction.wasm` file. The JavaScript wrapper computes nothing itself.

## Install

```sh
npm install @ricemath/conjunction
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load, ConjunctionError } from '@ricemath/conjunction';

// With no argument, load() reads the conjunction.wasm file of the package.
const m = await load();
const s1 = { r: [0, 0, 0], v: [0, 0, 0] };
const s2 = { r: [3, 4, 0], v: [-1, 0, 0] };
console.log(JSON.stringify(m.f64.closestApproach(s1, s2))); // {"t":3,"miss":4,"speed":1}
console.log(m.f64.normalInterval(-1, 1)); // 0.682689492137086
try {
  m.f64.normalInterval(NaN, NaN);
} catch (e) {
  if (e instanceof ConjunctionError) console.log(e.code); // invalid_input
}
```

## Example (browser)

In a browser, `load()` with no argument fetches `conjunction.wasm` from the folder of `conjunction.js`.
When a bundler moves the .wasm file, fetch the file yourself. Then pass the bytes or a `WebAssembly.Module` to `load()`.

```js
import { load } from '@ricemath/conjunction';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Choose `m.f64` or `m.f32` for each call. Both have the same members.

| Member | What it does |
| --- | --- |
| `call(name, args)` | Calls a function by name. Gives a list of numbers. |
| `closestApproach`, `encounterFrame` | Time, miss distance and speed of the closest approach, and the encounter frame. |
| `rtnFrame`, `covRtnToInertial`, `covInertialToRtn` | The RTN frame of a state, and covariance conversion between RTN and inertial. |
| `encounterPlane`, `encounterPlaneRtn` | The encounter plane miss and covariance, from inertial or RTN covariances. |
| `relativeStateRtn`, `missVectorRtn` | The relative state and the miss vector in RTN. |
| `principal2d`, `mahalanobis2d` | Principal axes and Mahalanobis distance of a 2D covariance. |
| `pcFoster`, `pcChan`, `pcEqualAreaSquare` | Probability of collision by the Foster, Chan and equal-area square methods. |
| `pcSmallRadius`, `pcSmallRadiusScaled` | Small-radius Pc, and the same with a covariance scale. |
| `pcMaxSmallRadius`, `pcMaxMajorAxis`, `pcMaxOrientationScale` | Maximum Pc, with the scale `k` that gives it. |
| `pcOrientationBounds`, `pcDilutionScales` | Pc bounds over orientation, and the scales of Pc dilution. |
| `normalInterval`, `normalCentred` | Normal probability of an interval. |
| `normalUpperTail`, `normalUpperQuantile`, `normalQuantile` | Normal tail and quantile functions. |
| `apsisGap` | Gap between the apsides of two orbits. |
| `encounterDuration`, `ellipsoidEntryExit`, `ellipsoidDuration` | Duration of an encounter, and entry and exit of an ellipsoid. |

The file `conjunction.d.ts` has the types of all arguments and results.

## Errors

A failed call throws `ConjunctionError`, a subclass of `Error`. It has the fields `status`, `code`, `input` and `reason`.
`status` is the full code. `code` is the status name. `input` names the input that failed. `reason` tells why.
The exported object `STATUS` holds these codes:

| Code | Status |
| --- | --- |
| `OK` | 0 |
| `INVALID_INPUT` | 1 |
| `NO_VALUE` | 2 |
| `NO_CONVERGENCE` | 3 |
| `NULL_POINTER` | 4 |
| `PANIC` | 5 |
| `UNKNOWN_ERROR` | 6 |
| `BAD_CALL` | 100 |

An unknown function name, a wrong argument count or a list of more than 16,777,216 values gives `BAD_CALL`. A panic in the module is a `WebAssembly.RuntimeError`, not a `ConjunctionError`.

## Numbers and accuracy

JavaScript numbers are f64. The `f32` members round every input to f32 (to nearest, ties to even). They return exact f32 results as JavaScript numbers.
A state is `{ r, v }` with two 3-vectors. A covariance is `{ xx, xy, xz, yy, yz, zz }`. An encounter is `{ xm, zm, sxx, sxz, szz }`. Lengths use L and times use t.
Use one module instance per thread. Serialize the calls to it.
The tests check the results against recorded reference values. This does not give a bound for every input. The results are not compared with another conjunction tool.

## Documentation

See the [full documentation](https://github.com/ricemath/ricemath-conjunction/blob/HEAD/docs/wasm.md) for the functions, arguments, records, errors and rules.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
