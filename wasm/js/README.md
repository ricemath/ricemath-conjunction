# @ricemath/conjunction, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

This package runs the library as a WebAssembly module with a small JavaScript wrapper. Every number comes from the packaged `conjunction.wasm` file. The wrapper computes nothing itself. It has TypeScript types.

## Install

```sh
npm install @ricemath/conjunction
```

- Node 22 or later, or a browser with WebAssembly. Each platform that runs one of them is supported.
- The package is an ES module only. It has no other dependency.
- The package on npm is `@ricemath/conjunction`. The newest release is 0.1.1.

Import line:

```js
import { load, ConjunctionError } from '@ricemath/conjunction';
```

## Quick start

### Node

This program gets a result:

```js
import { load } from '@ricemath/conjunction';

// With no argument, load() reads the conjunction.wasm file of the package.
const m = await load();
const s1 = { r: [0, 0, 0], v: [0, 0, 0] };
const s2 = { r: [3, 4, 0], v: [-1, 0, 0] };
console.log(JSON.stringify(m.f64.closestApproach(s1, s2)));
console.log(m.f64.normalInterval(-1, 1));
```

```text
{"t":3,"miss":4,"speed":1}
0.682689492137086
```

This program shows an error:

```js
import { load, ConjunctionError } from '@ricemath/conjunction';

const m = await load();
const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
try {
  m.f64.pcFoster(e, -1);
} catch (error) {
  if (!(error instanceof ConjunctionError)) throw error;
  console.log(error.code, error.input, error.reason);
}
```

```text
invalid_input r must be finite and greater than 0
```

### Browser

In a browser, `load()` with no argument fetches `conjunction.wasm` from the folder of `conjunction.js`.
When a bundler moves the .wasm file, fetch the file yourself. Then pass the bytes or a `WebAssembly.Module` to `load()`.

```js
import { load } from '@ricemath/conjunction';

const bytes = await (await fetch(wasmUrl)).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` gives an object with `version`, `exports`, `functionNames`, `f64` and `f32`. Choose `m.f64` or `m.f32` for each call. Both have the same functions. `f32` rounds each input to single precision.
Choose one length unit `L` and one time unit `t` for the whole call, for example kilometres and seconds. Positions, radii and semi-major axes use `L`. Velocities use `L/t`. Covariance entries use `L^2`. Angles use radians. Probabilities, factors and unit axes have no unit.

A `State` is `{ r, v }` with two arrays of 3 numbers. A `Cov3` is `{ xx, xy, xz, yy, yz, zz }`. An `Encounter` is `{ xm, zm, sxx, sxz, szz }`. A `Vec3` is an array of 3 numbers.
RTN means radial, transverse and normal: the axes that move with an object.

Each example below is the body of a program that starts with the import line and `const m = await load();`.

| Function | What it does |
| --- | --- |
| [`closestApproach`](#closestapproach) | Tells you when two objects come closest and how close they get. |
| [`encounterFrame`](#encounterframe) | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. |
| [`rtnFrame`](#rtnframe) | Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. |
| [`covRtnToInertial`](#covrtntoinertial) | Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. |
| [`covInertialToRtn`](#covinertialtortn) | Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. |
| [`encounterPlane`](#encounterplane) | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. |
| [`principal2d`](#principal2d) | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. |
| [`mahalanobis2d`](#mahalanobis2d) | Tells you how far the miss point is from the centre, counted in units of the uncertainty. |
| [`pcSmallRadius`](#pcsmallradius) | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. |
| [`normalInterval`](#normalinterval) | Tells you how much of a bell curve lies between two values. |
| [`normalCentred`](#normalcentred) | Tells you how much of a bell curve lies within a given distance of a centre. |
| [`pcFoster`](#pcfoster) | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. |
| [`pcChan`](#pcchan) | Gives the chance of a hit with a series. |
| [`pcEqualAreaSquare`](#pcequalareasquare) | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. |
| [`pcMaxSmallRadius`](#pcmaxsmallradius) | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. |
| [`apsisGap`](#apsisgap) | Tells you if the orbits of two objects can be at the same height at all. |
| [`encounterDuration`](#encounterduration) | Tells you how long two objects stay inside a screening sphere around one of them. |
| [`pcOrientationBounds`](#pcorientationbounds) | Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. |
| [`pcMaxMajorAxis`](#pcmaxmajoraxis) | Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. |
| [`pcMaxOrientationScale`](#pcmaxorientationscale) | Gives the worst chance of a hit when the uncertainty can turn and can change its size. |
| [`pcSmallRadiusScaled`](#pcsmallradiusscaled) | Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. |
| [`pcDilutionScales`](#pcdilutionscales) | Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. |
| [`normalUpperTail`](#normaluppertail) | Tells you how much of a bell curve lies above a value. |
| [`normalUpperQuantile`](#normalupperquantile) | Gives the value that has a given part of a bell curve above it. |
| [`normalQuantile`](#normalquantile) | Gives the value that has a given part of a bell curve below it. |
| [`ellipsoidEntryExit`](#ellipsoidentryexit) | Gives the time when a straight path enters an ellipsoid and the time when it leaves it. |
| [`ellipsoidDuration`](#ellipsoidduration) | Gives how long a straight path stays inside an ellipsoid. |
| [`encounterPlaneRtn`](#encounterplanertn) | Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. |
| [`relativeStateRtn`](#relativestatertn) | Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. |
| [`missVectorRtn`](#missvectorrtn) | Gives the vector from object 1 to object 2 on the RTN axes of object 1. |
| [`pcMonteCarlo`](#pcmontecarlo) | Estimates the chance of a hit by counting hits among draws that you supply. |
| [`mahalanobis3d`](#mahalanobis3d) | Gives the distance between two positions in standard deviations, in three dimensions. |
| [`mahalanobis3dCombined`](#mahalanobis3dcombined) | Gives the distance of one relative position in standard deviations of one combined covariance. |
| [`mahalanobis3dTail`](#mahalanobis3dtail) | Gives the chance that a normal error in three dimensions is at least a given distance. |

### `closestApproach`

- **In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.
- **Call:** `m.f64.closestApproach(s1, s2)`, or `m.f32.closestApproach(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
  | `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
- **Result:** `Approach`, a frozen object. An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).
  - `t` (unit: t): Time of closest approach after the common time (negative if the objects already move apart).
  - `miss` (unit: L): Smallest distance.
  - `speed` (unit: L/t): Relative speed.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - `ConjunctionError` with `code` `no_value`: Both velocities are equal, so there is no single closest time. Give two different velocities.
- **Example:**

  ```js
  const s1 = { r: [0, 0, 0], v: [0, 0, 0] };
  const s2 = { r: [3, 4, 0], v: [-1, 0, 0] };
  const result = m.f64.closestApproach(s1, s2);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"t":3,"miss":4,"speed":1}
  ```

- **Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `encounterFrame`

- **In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.
- **Call:** `m.f64.encounterFrame(s1, s2)`, or `m.f32.encounterFrame(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
  | `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
- **Result:** `Frame`, a frozen object. Unit vectors: `x` along the miss vector, `y` along the relative velocity, `z` is `x` cross `y`.
  - `x` (unit: none): Unit vector 1.
  - `y` (unit: none): Unit vector 2.
  - `z` (unit: none): Unit vector 3.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - `ConjunctionError` with `code` `no_value`: Both velocities are equal, so there is no single closest time. Give two different velocities.
- **Example:**

  ```js
  const s1 = { r: [0, 0, 0], v: [0, 0, 0] };
  const s2 = { r: [3, 4, 0], v: [-1, 0, 0] };
  const result = m.f64.encounterFrame(s1, s2);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"x":[0,1,0],"y":[-1,0,0],"z":[0,0,1]}
  ```

- **Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `rtnFrame`

- **In plain words:** Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. Use it to say "ahead", "above" and "to the side" of an object.
- **Call:** `m.f64.rtnFrame(s)`, or `m.f32.rtnFrame(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `State` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. |
- **Result:** `Frame`, a frozen object. Unit vectors: `x` radial (along the position), `y` transverse (`z` cross `x`), `z` normal (position cross velocity).
  - `x` (unit: none): Unit vector 1.
  - `y` (unit: none): Unit vector 2.
  - `z` (unit: none): Unit vector 3.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A number in `s` is not finite. Give finite numbers.
  - `ConjunctionError` with `code` `no_value`: The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
- **Example:**

  ```js
  const s = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const result = m.f64.rtnFrame(s);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"x":[1,0,0],"y":[0,1,0],"z":[0,0,1]}
  ```

- **Method:** It takes the radial axis along the position, the normal axis along position cross velocity, and the transverse axis as normal cross radial.

### `covRtnToInertial`

- **In plain words:** Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. Use it when your uncertainty comes in RTN form and the rest of your data is inertial.
- **Call:** `m.f64.covRtnToInertial(s, c)`, or `m.f32.covRtnToInertial(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `State` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. |
  | `c` | `Cov3` | L^2 | Position covariance of the object, in the same axes as the output. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. |
- **Result:** `Cov3 (frozen)`, a frozen object. The covariance in inertial axes.
  - `xx` (unit: L^2): Covariance entry.
  - `xy` (unit: L^2): Covariance entry.
  - `xz` (unit: L^2): Covariance entry.
  - `yy` (unit: L^2): Covariance entry.
  - `yz` (unit: L^2): Covariance entry.
  - `zz` (unit: L^2): Covariance entry.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A state or a covariance is not valid (the error names the input). Give finite numbers, a diagonal of at least 0 and minors of at least 0.
  - `ConjunctionError` with `code` `no_value`: The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
- **Example:**

  ```js
  const s = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const c = { xx: 4, xy: 0, xz: 0, yy: 1, yz: 0, zz: 2 };
  const result = m.f64.covRtnToInertial(s, c);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"xx":4,"xy":0,"xz":0,"yy":1,"yz":0,"zz":2}
  ```

- **Method:** It rotates the covariance matrix with the RTN axes of the state.

### `covInertialToRtn`

- **In plain words:** Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. Use it when you want to say how uncertain a position is ahead, above and to the side of the object.
- **Call:** `m.f64.covInertialToRtn(s, c)`, or `m.f32.covInertialToRtn(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s` | `State` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. |
  | `c` | `Cov3` | L^2 | Position covariance of the object, in the same axes as the output. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. |
- **Result:** `Cov3 (frozen)`, a frozen object. The covariance in RTN axes.
  - `xx` (unit: L^2): Covariance entry.
  - `xy` (unit: L^2): Covariance entry.
  - `xz` (unit: L^2): Covariance entry.
  - `yy` (unit: L^2): Covariance entry.
  - `yz` (unit: L^2): Covariance entry.
  - `zz` (unit: L^2): Covariance entry.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A state or a covariance is not valid (the error names the input). Give finite numbers, a diagonal of at least 0 and minors of at least 0.
  - `ConjunctionError` with `code` `no_value`: The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
- **Example:**

  ```js
  const s = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const c = { xx: 4, xy: 0, xz: 0, yy: 1, yz: 0, zz: 2 };
  const result = m.f64.covInertialToRtn(s, c);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"xx":4,"xy":0,"xz":0,"yy":1,"yz":0,"zz":2}
  ```

- **Method:** It rotates the covariance matrix into the RTN axes of the state.

### `encounterPlane`

- **In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.
- **Call:** `m.f64.encounterPlane(s1, s2, c1, c2)`, or `m.f32.encounterPlane(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
  | `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
  | `c1` | `Cov3` | L^2 | Position covariance of object 1, in the inertial axes of its state. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. |
  | `c2` | `Cov3` | L^2 | Position covariance of object 2, in the inertial axes of its state. | Same limits as `c1`. |
- **Result:** `Encounter (frozen)`, a frozen object. An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.
  - `xm` (unit: L): Miss point, first axis.
  - `zm` (unit: L): Miss point, second axis.
  - `sxx` (unit: L^2): Variance along the first axis.
  - `sxz` (unit: L^2): Covariance of the axes.
  - `szz` (unit: L^2): Variance along the second axis.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`). Give finite states, a diagonal of at least 0 and minors of at least 0.
  - `ConjunctionError` with `code` `no_value`: Both velocities are equal, so there is no single closest time. Give two different velocities.
  - `ConjunctionError` with `code` `no_value`: A result is not finite. Check the size of the numbers.
- **Example:**

  ```js
  const s1 = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const s2 = { r: [7000.1, 0.5, -0.2], v: [0, -7.4, 0.3] };
  const c1 = { xx: 1, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  const c2 = { xx: 1, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  const result = m.f64.encounterPlane(s1, s2, c1, c2);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"xm":0.21461566330463244,"zm":0,"sxx":2,"sxz":0,"szz":2}
  ```

- **Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### `principal2d`

- **In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.
- **Call:** `m.f64.principal2d(sxx, sxy, syy)`, or `m.f32.principal2d(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sxx` | `number` | L^2 | Variance along the first axis. | Finite and at least 0. |
  | `sxy` | `number` | L^2 | Covariance of the two axes. | Finite; `sxy^2` must not be more than `sxx * syy`. |
  | `syy` | `number` | L^2 | Variance along the second axis. | Finite and at least 0. |
- **Result:** `Principal2`, a frozen object. A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).
  - `var_major` (unit: L^2): The larger eigenvalue.
  - `var_minor` (unit: L^2): The smaller eigenvalue, at least 0.
  - `angle` (unit: radians): Direction of the long axis, above -pi/2 and up to pi/2.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input). Correct the covariance. Zero and singular matrices are accepted.
  - `ConjunctionError` with `code` `no_value`: A result is too large for the number type. Use smaller numbers.
- **Example:**

  ```js
  const sxx = 4;
  const sxy = 0;
  const syy = 1;
  const result = m.f64.principal2d(sxx, sxy, syy);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"var_major":4,"var_minor":1,"angle":0}
  ```

- **Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `mahalanobis2d`

- **In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.
- **Call:** `m.f64.mahalanobis2d(e)`, or `m.f32.mahalanobis2d(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
- **Result:** `number` (f64). A number without unit: the distance in standard deviations.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `no_value`: The result is not finite. Check that the numbers are in a sensible range.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const result = m.f64.mahalanobis2d(e);
  console.log(result);
  ```
  ```text
  0.7071067811865475
  ```

- **Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### `pcSmallRadius`

- **In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.
- **Call:** `m.f64.pcSmallRadius(e, r)`, or `m.f32.pcSmallRadius(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `number` (f64). The probability of collision, a number without unit.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: The result is not finite. Check that the numbers are in a sensible range.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcSmallRadius(e, r);
  console.log(result);
  ```
  ```text
  0.048675048941962805
  ```

- **Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### `normalInterval`

- **In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.
- **Call:** `m.f64.normalInterval(lo, hi)`, or `m.f32.normalInterval(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lo` | `number` | standard deviations | Lower bound. Can be minus infinity. | Not NaN. |
  | `hi` | `number` | standard deviations | Upper bound. Can be plus infinity. | Not NaN; at least `lo`. |
- **Result:** `number` (f64). The probability, from 0 to 1. Equal bounds give 0.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input). Give ordered numbers.
- **Example:**

  ```js
  const lo = -1;
  const hi = 1;
  const result = m.f64.normalInterval(lo, hi);
  console.log(result);
  ```
  ```text
  0.682689492137086
  ```

- **Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `normalCentred`

- **In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.
- **Call:** `m.f64.normalCentred(centre, half)`, or `m.f32.normalCentred(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `centre` | `number` | standard deviations | Middle of the range. | Finite. |
  | `half` | `number` | standard deviations | Half width of the range. | Finite and at least 0. |
- **Result:** `number` (f64). The probability, from 0 to 1.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input). Give finite numbers and a half width of at least 0.
- **Example:**

  ```js
  const centre = 0;
  const half = 1;
  const result = m.f64.normalCentred(centre, half);
  console.log(result);
  ```
  ```text
  0.682689492137086
  ```

- **Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `pcFoster`

- **In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.
- **Call:** `m.f64.pcFoster(e, r)`, or `m.f32.pcFoster(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `number` (f64). The probability of collision, a number from 0 to 1, without unit.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: The smaller standard deviation is zero, or a value is not finite. Check the covariance.
  - `ConjunctionError` with `code` `no_convergence`: The numerical integration does not converge within 10 refinements. Try `pc_chan` to get a second answer.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcFoster(e, r);
  console.log(result);
  ```
  ```text
  0.04755089469812954
  ```

- **Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `pcChan`

- **In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.
- **Call:** `m.f64.pcChan(e, r)`, or `m.f32.pcChan(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `number` (f64). The probability of collision, a number without unit.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: A value is not finite. Check the numbers.
  - `ConjunctionError` with `code` `no_convergence`: The series needs more than 100000 terms, or the mixture needs more than 2^20 terms. Try `pc_foster`.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcChan(e, r);
  console.log(result);
  ```
  ```text
  0.04755089469812953
  ```

- **Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `pcEqualAreaSquare`

- **In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.
- **Call:** `m.f64.pcEqualAreaSquare(e, r)`, or `m.f32.pcEqualAreaSquare(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `number` (f64). The probability of collision, a number without unit.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: The smaller standard deviation is zero, or a value is not finite. Check the covariance.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcEqualAreaSquare(e, r);
  console.log(result);
  ```
  ```text
  0.047499393155920784
  ```

- **Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `pcMaxSmallRadius`

- **In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.
- **Call:** `m.f64.pcMaxSmallRadius(e, r)`, or `m.f32.pcMaxSmallRadius(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `PcMax`, a frozen object. The largest small-radius probability and the factor `k` where it happens.
  - `pc` (unit: none): The largest probability.
  - `k` (unit: none): The factor of the standard deviations where it happens.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: The miss is zero, or a result is not finite. Give an encounter with a miss that is not zero.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcMaxSmallRadius(e, r);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"pc":0.09196986029286061,"k":0.5}
  ```

- **Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### `apsisGap`

- **In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.
- **Call:** `m.f64.apsisGap(a1, e1, a2, e2)`, or `m.f32.apsisGap(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a1` | `number` | L | Semi-major axis of orbit 1 (half the long axis). | Finite and greater than 0. |
  | `e1` | `number` | none | Eccentricity of orbit 1. | At least 0 and less than 1. |
  | `a2` | `number` | L | Semi-major axis of orbit 2. | Same limits as `a1`. |
  | `e2` | `number` | none | Eccentricity of orbit 2. | Same limits as `e1`. |
- **Result:** `number` (f64). The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: An axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input). Correct the orbit.
  - `ConjunctionError` with `code` `no_value`: The gap is not finite. Check the numbers.
- **Example:**

  ```js
  const a1 = 7000;
  const e1 = 0.001;
  const a2 = 7500;
  const e2 = 0.002;
  const result = m.f64.apsisGap(a1, e1, a2, e2);
  console.log(result);
  ```
  ```text
  478.0000000000009
  ```

- **Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `encounterDuration`

- **In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.
- **Call:** `m.f64.encounterDuration(miss, speed, d)`, or `m.f32.encounterDuration(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `miss` | `number` | L | Miss distance. | Finite and at least 0. |
  | `speed` | `number` | L/t | Relative speed. | Finite and greater than 0. |
  | `d` | `number` | L | Radius of the screening sphere (not the diameter). | Finite and greater than 0. |
- **Result:** `number` (f64). The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input). Correct the input.
  - `ConjunctionError` with `code` `no_value`: The result is not finite. Check the numbers.
- **Example:**

  ```js
  const miss = 3;
  const speed = 2;
  const d = 5;
  const result = m.f64.encounterDuration(miss, speed, d);
  console.log(result);
  ```
  ```text
  4
  ```

- **Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `pcOrientationBounds`

- **In plain words:** Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. Use it when you do not know the direction of the uncertainty.
- **Call:** `m.f64.pcOrientationBounds(e, r)`, or `m.f32.pcOrientationBounds(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `readonly number[]` with two numbers. The smallest probability, then the largest, without unit. JavaScript gives an array of two numbers; C gives `lo` then `hi`.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: A covariance eigenvalue is zero. Give a covariance that is positive definite.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcOrientationBounds(e, r);
  console.log(JSON.stringify(result));
  ```
  ```text
  [0.04867504894196279,0.04867504894196279]
  ```

- **Method:** It puts the miss along the shorter axis of the uncertainty for the smallest Pc, and along the longer axis for the largest Pc.

### `pcMaxMajorAxis`

- **In plain words:** Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. Use it for a careful answer when the long axis is the least certain.
- **Call:** `m.f64.pcMaxMajorAxis(e, r)`, or `m.f32.pcMaxMajorAxis(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `PcMax`, a frozen object. The largest probability and the factor `k` of the long axis where it happens.
  - `pc` (unit: none): The largest probability.
  - `k` (unit: none): The factor of the standard deviations where it happens.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: The miss is zero, or a result is not finite. Give an encounter with a miss that is not zero.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcMaxMajorAxis(e, r);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"pc":0.053610242810044166,"k":0.7071067811865475}
  ```

- **Method:** It scales the long axis of the covariance and finds the scale that gives the largest small-radius Pc.

### `pcMaxOrientationScale`

- **In plain words:** Gives the worst chance of a hit when the uncertainty can turn and can change its size. Use it for the most careful answer.
- **Call:** `m.f64.pcMaxOrientationScale(e, r)`, or `m.f32.pcMaxOrientationScale(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
- **Result:** `PcMax`, a frozen object. The largest probability and the factor `k` where it happens.
  - `pc` (unit: none): The largest probability.
  - `k` (unit: none): The factor of the standard deviations where it happens.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `no_value`: The miss is zero, or a result is not finite. Give an encounter with a miss that is not zero.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const result = m.f64.pcMaxOrientationScale(e, r);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"pc":0.09196986029286058,"k":0.5}
  ```

- **Method:** It finds the largest small-radius Pc over the direction of the covariance and a scale of the covariance.

### `pcSmallRadiusScaled`

- **In plain words:** Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. Use it to see how the chance changes if your uncertainty is wrong.
- **Call:** `m.f64.pcSmallRadiusScaled(e, r, k)`, or `m.f32.pcSmallRadiusScaled(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
  | `k` | `number` | none | Factor for the standard deviations (the covariance is multiplied by `k^2`). | Finite and greater than 0. |
- **Result:** `number` (f64). The probability of collision, a number without unit.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `invalid_input`: `k` is not finite or is 0 or less (the error names `k`). Give a finite factor greater than 0.
  - `ConjunctionError` with `code` `no_value`: The result is not finite. Check that the numbers are in a sensible range.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const k = 2;
  const result = m.f64.pcSmallRadiusScaled(e, r, k);
  console.log(result);
  ```
  ```text
  0.01467832910646056
  ```

- **Method:** It multiplies the covariance by `k^2` and then uses the small-radius formula.

### `pcDilutionScales`

- **In plain words:** Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. Use it to see how far a bigger uncertainty can lower the chance of a hit.
- **Call:** `m.f64.pcDilutionScales(e, r, threshold)`, or `m.f32.pcDilutionScales(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
  | `r` | `number` | L | Hard-body radius. | Finite and greater than 0. |
  | `threshold` | `number` | none | Probability limit. | Finite and greater than 0, and not more than the largest Pc of the encounter. |
- **Result:** `readonly number[]` with two numbers. The lower factor, then the upper factor, without unit. JavaScript gives an array of two numbers; C gives `lo` then `hi`.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant). Give a finite encounter with a positive definite covariance.
  - `ConjunctionError` with `code` `invalid_input`: `r` is not finite or is 0 or less (the error names `r`). Give a finite radius greater than 0.
  - `ConjunctionError` with `code` `invalid_input`: `threshold` is not finite or is 0 or less (the error names `threshold`). Give a finite limit greater than 0.
  - `ConjunctionError` with `code` `no_value`: The miss is zero, the threshold is more than the largest Pc, or a result is not finite. Lower the threshold.
- **Example:**

  ```js
  const e = { xm: 1, zm: 0, sxx: 2, sxz: 0, szz: 2 };
  const r = 0.5;
  const threshold = 0.01;
  const result = m.f64.pcDilutionScales(e, r, threshold);
  console.log(JSON.stringify(result));
  ```
  ```text
  [0.2285944321701493,2.4484104734479244]
  ```

- **Method:** It solves the small-radius Pc formula for the two scales where Pc equals the threshold, with the Lambert W function.

### `normalUpperTail`

- **In plain words:** Tells you how much of a bell curve lies above a value. Use it to find the chance of a very large value.
- **Call:** `m.f64.normalUpperTail(x)`, or `m.f32.normalUpperTail(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `number` | standard deviations | The value above which the tail is counted. | Not NaN. |
- **Result:** `number` (f64). The probability, from 0 to 1.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `x` is NaN. Give a number.
- **Example:**

  ```js
  const x = 1.96;
  const result = m.f64.normalUpperTail(x);
  console.log(result);
  ```
  ```text
  0.024997895148220435
  ```

- **Method:** It uses a stable form of the error function, so small tails keep their digits.

### `normalUpperQuantile`

- **In plain words:** Gives the value that has a given part of a bell curve above it. Use it to turn a chance into a distance in standard deviations.
- **Call:** `m.f64.normalUpperQuantile(q)`, or `m.f32.normalUpperQuantile(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q` | `number` | none | Probability above the wanted value. | Greater than 0 and less than 1. |
- **Result:** `number` (f64). The value, in standard deviations.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `q` is not greater than 0 and less than 1 (the error names `q`). Give a probability between 0 and 1.
- **Example:**

  ```js
  const q = 0.025;
  const result = m.f64.normalUpperQuantile(q);
  console.log(result);
  ```
  ```text
  1.959963984540054
  ```

- **Method:** It inverts the upper tail of the standard normal distribution.

### `normalQuantile`

- **In plain words:** Gives the value that has a given part of a bell curve below it. Use it to turn a chance into a distance in standard deviations.
- **Call:** `m.f64.normalQuantile(p)`, or `m.f32.normalQuantile(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `number` | none | Probability below the wanted value. | Greater than 0 and less than 1. |
- **Result:** `number` (f64). The value, in standard deviations.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `p` is not greater than 0 and less than 1 (the error names `p`). Give a probability between 0 and 1.
- **Example:**

  ```js
  const p = 0.975;
  const result = m.f64.normalQuantile(p);
  console.log(result);
  ```
  ```text
  1.9599639845400536
  ```

- **Method:** It inverts the distribution function of the standard normal distribution.

### `ellipsoidEntryExit`

- **In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the screening volume is an ellipsoid, not a sphere.
- **Call:** `m.f64.ellipsoidEntryExit(dr, dv, axes)`, or `m.f32.ellipsoidEntryExit(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dr` | `Vec3` | L | Relative position of the two objects. | Three finite numbers. |
  | `dv` | `Vec3` | L/t | Relative velocity of the two objects. | Three finite numbers; not all zero. |
  | `axes` | `Vec3` | L | Lengths of the three semi-axes of the ellipsoid. | Three finite numbers greater than 0. |
- **Result:** `readonly number[]` with two numbers. The entry time, then the exit time, in `t`. A time can be negative. JavaScript gives an array of two numbers; C gives `lo` then `hi`.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `dr` or `dv` is not finite, or `axes` is not finite and greater than 0 (the error names the input). Correct the input.
  - `ConjunctionError` with `code` `no_value`: The relative velocity is zero, or the path misses the ellipsoid. Give a moving path that crosses the ellipsoid.
- **Example:**

  ```js
  const dr = [-10, 0, 0];
  const dv = [1, 0, 0];
  const axes = [2, 1, 1];
  const result = m.f64.ellipsoidEntryExit(dr, dv, axes);
  console.log(JSON.stringify(result));
  ```
  ```text
  [8,12]
  ```

- **Method:** It scales the path by the axes, then solves a quadratic equation for the two times where the path meets the unit sphere.

### `ellipsoidDuration`

- **In plain words:** Gives how long a straight path stays inside an ellipsoid. Use it to find the length of an encounter with a screening ellipsoid.
- **Call:** `m.f64.ellipsoidDuration(dr, dv, axes)`, or `m.f32.ellipsoidDuration(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `dr` | `Vec3` | L | Relative position of the two objects. | Three finite numbers. |
  | `dv` | `Vec3` | L/t | Relative velocity of the two objects. | Three finite numbers; not all zero. |
  | `axes` | `Vec3` | L | Lengths of the three semi-axes of the ellipsoid. | Three finite numbers greater than 0. |
- **Result:** `number` (f64). The time inside the ellipsoid, in `t`. It is 0 when the path misses.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `dr` or `dv` is not finite, or `axes` is not finite and greater than 0 (the error names the input). Correct the input.
  - `ConjunctionError` with `code` `no_value`: The relative velocity is zero. Give a moving path.
- **Example:**

  ```js
  const dr = [-10, 0, 0];
  const dv = [1, 0, 0];
  const axes = [2, 1, 1];
  const result = m.f64.ellipsoidDuration(dr, dv, axes);
  console.log(result);
  ```
  ```text
  4
  ```

- **Method:** It uses the same quadratic equation as `ellipsoid_entry_exit` and gives the time between the two roots.

### `encounterPlaneRtn`

- **In plain words:** Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. Use it when your covariances come in RTN form.
- **Call:** `m.f64.encounterPlaneRtn(s1, s2, c1Rtn, c2Rtn)`, or `m.f32.encounterPlaneRtn(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
  | `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
  | `c1Rtn` | `Cov3` | L^2 | Position covariance of object 1, in the RTN axes of `s1`. | Same limits as `c1`. |
  | `c2Rtn` | `Cov3` | L^2 | Position covariance of object 2, in the RTN axes of `s2`. | Same limits as `c1`. |
- **Result:** `Encounter (frozen)`, a frozen object. The encounter: miss point and combined covariance in the encounter plane.
  - `xm` (unit: L): Miss point, first axis.
  - `zm` (unit: L): Miss point, second axis.
  - `sxx` (unit: L^2): Variance along the first axis.
  - `sxz` (unit: L^2): Covariance of the axes.
  - `szz` (unit: L^2): Variance along the second axis.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A state or a covariance is not valid (the error names the input). Give finite numbers, a diagonal of at least 0 and minors of at least 0.
  - `ConjunctionError` with `code` `no_value`: Both velocities are equal, so there is no single closest time. Give two different velocities.
  - `ConjunctionError` with `code` `no_value`: The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
- **Example:**

  ```js
  const s1 = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const s2 = { r: [7000.1, 0.5, -0.2], v: [0, -7.4, 0.3] };
  const c1Rtn = { xx: 1, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  const c2Rtn = { xx: 1, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  const result = m.f64.encounterPlaneRtn(s1, s2, c1Rtn, c2Rtn);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"xm":0.21461566330463244,"zm":0,"sxx":2,"sxz":0,"szz":1.9999999999999998}
  ```

- **Method:** It rotates each covariance to inertial axes with the RTN axes of its own state, and then follows the method of `encounter_plane`.

### `relativeStateRtn`

- **In plain words:** Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. Use it to say where the second object is ahead, above or beside the first.
- **Call:** `m.f64.relativeStateRtn(s1, s2)`, or `m.f32.relativeStateRtn(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
  | `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
- **Result:** `StateResult`, a frozen object. The relative position and the relative velocity on the RTN axes of `s1`.
  - `r` (unit: L): Relative position.
  - `v` (unit: L/t): Relative velocity.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - `ConjunctionError` with `code` `no_value`: The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
- **Example:**

  ```js
  const s1 = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const s2 = { r: [7000.1, 0.5, -0.2], v: [0, -7.4, 0.3] };
  const result = m.f64.relativeStateRtn(s1, s2);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"r":[0.1000000000003638,0.5,-0.2],"v":[0,-14.9,0.3]}
  ```

- **Method:** It subtracts the two states and writes the difference on the RTN axes of the first object.

### `missVectorRtn`

- **In plain words:** Gives the vector from object 1 to object 2 on the RTN axes of object 1. Use it to see on which side the miss happens.
- **Call:** `m.f64.missVectorRtn(s1, s2)`, or `m.f32.missVectorRtn(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
  | `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
- **Result:** `readonly number[]` with three numbers (`Vec3`). The relative position, in `L`, on the RTN axes of `s1`. JavaScript gives an array of three numbers.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A number in `s1` or `s2` is not finite (the error names `s1` or `s2`). Give finite numbers.
  - `ConjunctionError` with `code` `no_value`: The position is zero or parallel to the velocity, so the RTN axes do not exist. Give a state with a position that is not zero and a velocity that is not parallel to it.
- **Example:**

  ```js
  const s1 = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const s2 = { r: [7000.1, 0.5, -0.2], v: [0, -7.4, 0.3] };
  const result = m.f64.missVectorRtn(s1, s2);
  console.log(JSON.stringify(result));
  ```
  ```text
  [0.1000000000003638,-0.003822602431337141,-0.18985592075641605]
  ```

- **Method:** It subtracts the two positions and writes the difference on the RTN axes of the first object.

### `pcMonteCarlo`

- **In plain words:** Estimates the chance of a hit by counting the sample points that fall inside the hard-body sphere. You supply the random draws, so the result repeats exactly.
- **Call:** `m.f64.pcMonteCarlo(relative, covariance, r, alpha, normals)`, or `m.f32.pcMonteCarlo(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `relative` | `State` | L, L/t | Mean relative state: position `r` and velocity `v`. | All six numbers must be finite. |
  | `covariance` | `number[]` | L^2, L^2/t, L^2/t^2 | The 6 by 6 relative covariance, 36 numbers, row-major, order rx ry rz vx vy vz. | Finite, symmetric, positive semi-definite. |
  | `r` | `number` | L | Combined hard-body radius. | Finite and greater than 0. |
  | `alpha` | `number` | none | Total error level of the two-sided confidence interval. | In (0, 1). |
  | `normals` | `number[]` | none | Standard normal draws, six per sample. | Not empty, a multiple of six, all finite. |
- **Result:** `MonteCarlo`: `hits` (count), `samples` (count), `pc` (hits divided by samples), `lo` and `hi` (confidence bounds, in [0, 1]).
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: An input is not finite or is out of range (the error names `relative`, `covariance`, `r`, `alpha` or `normals`). Correct the named input.
  - `ConjunctionError` with `code` `no_value`: The covariance cannot be factored. Give a positive semi-definite covariance.
- **Example:**

  ```js
  const relative = { r: [0, 0, 0], v: [0, 1, 0] };
  const covariance = Array.from({ length: 36 }, (_, i) => (i % 7 === 0 && i < 18 ? 1 : 0));
  const result = m.f64.pcMonteCarlo(relative, covariance, 1, 0.05, [0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0]);
  console.log(JSON.stringify(result));
  ```
  ```text
  {"hits":1,"samples":3,"pc":0.3333333333333333,"lo":0,"hi":1}
  ```

- **Method:** It adds the draws, scaled by the Cholesky factor of the covariance, to the mean state, finds the closest approach of each sample on a straight line, and counts a hit when the miss distance is strictly below `r`. The bounds are the conservative binomial interval.

### `mahalanobis3d`

- **In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.
- **Call:** `m.f64.mahalanobis3d(r1, r2, c1, c2)`, or `m.f32.mahalanobis3d(...)` for single precision (the same arguments; the inputs are rounded to f32 and the result is an exact f32 value).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | `number[]` | L | Position of object 1, three numbers. | Finite. |
  | `r2` | `number[]` | L | Position of object 2, three numbers. | Finite. |
  | `c1` | `Cov3` | L^2 | Position covariance of object 1. | Finite. |
  | `c2` | `Cov3` | L^2 | Position covariance of object 2. | Finite. The sum of `c1` and `c2` must be positive definite. |
- **Result:** A number without unit: the distance in standard deviations.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A part of `r1`, `r2`, `c1` or `c2` is not finite, or the sum of `c1` and `c2` is not positive definite (the error names `c2`). Correct the named input.
  - `ConjunctionError` with `code` `no_value`: The result is above the largest value of the type. Scale the inputs.
- **Example:**

  ```js
  const unit = { xx: 1, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  console.log(m.f64.mahalanobis3d([0, 0, 0], [3, 4, 0], unit, unit));
  ```
  ```text
  3.5355339059327373
  ```

- **Method:** It takes the difference of the positions, adds the covariances, makes a Cholesky factor of the sum and solves a triangular system. It forms no inverse.

### `mahalanobis3dCombined`

- **In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.
- **Call:** `m.f64.mahalanobis3dCombined(r, c)`, or `m.f32.mahalanobis3dCombined(...)` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | `number[]` | L | Relative position, three numbers. | Finite. |
  | `c` | `Cov3` | L^2 | Combined covariance. | Finite and positive definite. |
- **Result:** A number without unit: the distance in standard deviations.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: A part of `r` or `c` is not finite, or `c` is not positive definite (the error names `c`). Correct the named input.
  - `ConjunctionError` with `code` `no_value`: The result is above the largest value of the type. Scale the inputs.
- **Example:**

  ```js
  const c = { xx: 4, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  console.log(m.f64.mahalanobis3dCombined([2, 0, 0], c));
  ```
  ```text
  1
  ```

- **Method:** It is `mahalanobis3d` for one combined covariance: the square root of the relative position times the inverse covariance times the relative position.

### `mahalanobis3dTail`

- **In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.
- **Call:** `m.f64.mahalanobis3dTail(d)`, or `m.f32.mahalanobis3dTail(d)` for single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | `number` | none | Distance in standard deviations. | Finite and at least 0. |
- **Result:** A number from 0 to 1: the chance of a length of at least `d`.
- **Errors:**
  - `ConjunctionError` with `code` `invalid_input`: `d` is not finite or is less than 0 (the error names `d`). Correct the input.
  - `ConjunctionError` with `code` `no_value`: `d` is above the largest value that has a result.
- **Example:**

  ```js
  console.log(m.f64.mahalanobis3dTail(2));
  ```
  ```text
  0.26146412994911067
  ```

- **Method:** The result is `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`, the upper tail of the chi distribution with three degrees of freedom.

## Numbers with an uncertainty

A plain call does not change. These two calls give the same nominal value:

```js
const lo = { value: -1, stdDev: 0.01 };
const hi = { value: 1, stdDev: 0.02 };

// Plain call: numbers in, one number out.
console.log(m.f64.normalInterval(-1, 1));

// Call with records: the same function name, records mixed with numbers.
const r = m.f64.normalInterval(lo, hi);
console.log(r.value);
console.log(r.stdDev);
console.log(r.gradient);
```

```text
0.682689492137086
0.682689492137086
0.005410629885896797
[ -0.24197072451914337, 0.24197072451914337 ]
```

Plain calls do not change: same signature, same errors, same return type and same result bits. The wrapper
looks for records only after the numeric path rejects an argument as not a number, so a plain call costs
nothing more.

- A record is `{ value, stdDev }`. The standard deviation uses the unit of the input.
- A plain number is exact: its deviation is 0.
- **Records are independent.** The wrapper treats each record as independent of all the others. If two
  inputs are correlated, do not use the deviation of the result. Use the `gradient` and compute the
  variance yourself: `sum over i, j of g[i] * g[j] * u[i] * u[j] * r[i][j]`, with `g` the gradient, `u` the
  deviations and `r` the correlations. For two inputs with a correlation of 0.5, the deviation is
  `Math.sqrt((g0*u0)**2 + (g1*u1)**2 + 2*0.5*g0*g1*u0*u1)`. For the example above it is
  `0.004191055888114086`.
- The result has `value`, `stdDev` and `gradient` (the partial derivatives in the order of the arguments;
  the encounter record gives `xm zm sxx sxz szz` first), the names of the `inputs`, a list `warnings` and a
  list `unavailable`. A function with more than one output gives `value`, `stdDev` and `gradient` in the
  shape of its plain result.
- Records are accepted by `principal2d`, `pcSmallRadius`, `normalInterval`, `normalCentred`, `pcFoster`,
  `pcChan`, `pcEqualAreaSquare`, `pcMaxSmallRadius`, `apsisGap`, `encounterDuration`,
  `pcOrientationBounds`, `pcMaxMajorAxis`, `pcMaxOrientationScale`, `pcSmallRadiusScaled`,
  `pcDilutionScales`, `normalUpperTail`, `normalUpperQuantile` and `normalQuantile`. The `f32` functions
  do not take records. Other functions throw a `TypeError` for a record.
- An `Uncertain` object of RiceMath is rejected with a `ConjunctionError`: its correlations would be lost.
- A negative, infinite or NaN `stdDev` gives `invalid_input` with `input` equal to `std_dev`.
- When the interval of two deviations around an input reaches a limit of the function, the result is
  complete and has a `near_limit` entry in `warnings` that names the input. The wrapper also calls
  `console.warn`.
- When the formula changes across a seam and the step is more than 0.01 of the deviation, the output is
  `null` and `unavailable` names the reason. The other outputs are normal. When no output is available the
  call throws `ConjunctionError` with the code `unavailable`.

## Errors

A failed call throws `ConjunctionError`, a subclass of `Error`. It has these fields:

- `status`: the full code, including the position of the input.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the input that failed, or an empty string.
- `reason`: the cause, in words.

The exported object `STATUS` holds these codes:

| Name | Status | When |
| --- | --- | --- |
| `OK` | 0 | The call worked. |
| `INVALID_INPUT` | 1 | An input is wrong. `input` names it. |
| `NO_VALUE` | 2 | The inputs are valid, but the answer is not a finite number. |
| `NO_CONVERGENCE` | 3 | A series or an iteration did not finish. |
| `NULL_POINTER` | 4 | Not given by the named functions. |
| `PANIC` | 5 | An internal error. |
| `UNKNOWN_ERROR` | 6 | An error of an unknown kind. |
| `UNAVAILABLE` | 7 | A call with records gave no output with a finite linear uncertainty. |
| `BAD_CALL` | 100 | An unknown function name, a wrong argument count, or a list of more than 16,777,216 values in `call()`. |

A panic in the module is a `WebAssembly.RuntimeError`, not a `ConjunctionError`.

## Number types

The plain names take JavaScript numbers and use double precision. A name ending in
`F32` rounds each input with `Math.fround`, computes in single precision, and returns
single precision numbers in the same result shape. The existing `m.f32` namespace
continues to work. Both namespaces also have the new endings. These new methods
are non-enumerable, so `Object.keys` still gives the established plain method list.

A name ending in `Ratio` accepts signed 64-bit `bigint` integers or
`{ num, den }` records with signed 64-bit bigint parts. Mix these in one call,
including the numeric fields of records and arrays. A zero denominator or a part
outside the signed 64-bit range is an error. An integer that a JavaScript number
cannot hold exactly, such as `9007199254740993n`, is also an error. Each fraction
is rounded once to double precision. All currently available ratio results are
rounded numbers, in the same shape as the plain result.

```js
console.log(m.f64.encounterDuration(0, 1, 1));
console.log(m.f64.encounterDurationF32(0, 1, 1));
console.log(m.f64.encounterDurationRatio(0n, 1n, { num: 1n, den: 1n }));
```
```text
2
2
2
```

Inputs outside the finite single precision range are errors in the `F32` forms.
The following forms are unavailable. The batch operations need an adapter for
caller-owned output arrays; other absent ratio forms follow the shared inventory.

<!-- number-forms:start -->

| Function | Unavailable forms and reason |
| --- | --- |
| `closest_approach` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `encounter_frame` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `rtn_frame` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `cov_rtn_to_inertial` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `cov_inertial_to_rtn` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `encounter_plane_rtn` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `relative_state_rtn` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `miss_vector_rtn` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `apsis_gap_batch` | The JavaScript binding has no caller-owned batch output adapter. |
| `encounter_duration_batch` | The JavaScript binding has no caller-owned batch output adapter. |
| `mahalanobis_3d` | Ratio and integer forms: uncertain: covariance matrix inputs; one standard deviation per element without the correlations is misleading; ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `mahalanobis_3d_combined` | Ratio and integer forms: uncertain: covariance matrix input; one standard deviation per element without the correlations is misleading; ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `mahalanobis_3d_batch` | The JavaScript binding has no caller-owned batch output adapter. |
| `encounter_plane` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `mahalanobis_2d` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `ellipsoid_entry_exit` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |
| `ellipsoid_duration` | Ratio and integer forms: ratio: structured real inputs are not supported by the generator; integer: structured real inputs are not supported by the generator |

<!-- number-forms:end -->

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json) compares 14 functions of the Rust core with reference values.
The reference values come from mpmath at 60 digits, with numpy and scipy cross-checks where recorded.
The report has 757 rows in f64 and 743 rows in f32.
The error of a row is the absolute error divided by `EPSILON * scale`. `EPSILON` is the gap between 1 and the next larger number of the type.
The largest error is 0.7193 in f64 and 0.8101 in f32.
The JavaScript module gives the same results as the Rust core.
The report does not give an error bound for every input. It does not compare the results with another conjunction tool.

The batch functions are in the Rust library only.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch

The batch forms are not in this language: a call passes one list of numbers and has no output slice. Call the single forms in a loop.

## Release notes

Newest first. Only changes that a JavaScript or TypeScript user can see are here.

### 0.1.1 (2026-12-10)

- npm package `@ricemath/conjunction`.
- A WebAssembly module with a JavaScript wrapper: 31 functions in f64 and f32.

Read the [full change log](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

To report a problem or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).

## Technical notes

The text below is for maintainers. The full description of the module is in [docs/wasm.md](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/wasm.md).

### Functions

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

### Wrapper rules

JavaScript numbers are f64. The `f32` members round every input to f32 (to nearest, ties to even). They return exact f32 results as JavaScript numbers.
A state is `{ r, v }` with two 3-vectors. A covariance is `{ xx, xy, xz, yy, yz, zz }`. An encounter is `{ xm, zm, sxx, sxz, szz }`. Lengths use L and times use t.
Use one module instance per thread. Serialize the calls to it.
The tests check the results against recorded reference values. This does not give a bound for every input. The results are not compared with another conjunction tool.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
