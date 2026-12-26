# ricemath-conjunction, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

## Install

Nothing is in a store or a registry today. You build from a checkout of the repository. There are two add-ins:

- **Office add-in** (`excel/`): works in Excel for the web, Mac and Windows where Office add-ins run. It calls a WebAssembly module. Choose it first.
- **XLL add-in** (`excel-xll/`): a native file for 64-bit Excel for Windows desktop only. Choose it when you want local computation without a web page. Read the [XLL page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel-xll.md).

Both give the same function names with the prefix `CONJUNCTION.`. The import line is the formula itself: type `=CONJUNCTION.NORMAL_QUANTILE(0.975)` in a cell.
The steps to build and load the Office add-in are in [Build and sideload](#build-and-sideload).

Nothing is published: no AppSource listing and no npm package. The Office.js chain contains
custom functions, generated metadata, a manifest, a shared runtime page, and Node checks.
The native XLL chain follows this Office.js chain and has separate build and host requirements.
The gate checks the add-in without Excel; owner sideload checks are still needed in Excel.

## Quick start

Run the checked example from the repository root. The first lines get results. The last two lines show errors.

Run the checked example from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_conjunction_wasm.wasm
```

The five successful formulas cover covariance principal axes, normal probabilities and quantiles,
and orbit screening. Commas separate spill cells in the printed principal-axis row. The last two
rows show a real invalid-input error and an intentionally unknown wrapper dispatch through the same
Excel error mapper. The dispatch row demonstrates `#VALUE!`; it is not a worksheet formula.
The text following each error code is the hover message. `docs.test.ts` checks the output and the
complete example source below.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Value (12 significant digits) or error with hover message
=CONJUNCTION.PRINCIPAL_2D(4,0,1) | 4.00000000000, 1.00000000000, 0.00000000000
=CONJUNCTION.NORMAL_INTERVAL(-1,1) | 0.682689492137
=CONJUNCTION.NORMAL_QUANTILE(0.975) | 1.95996398454
=CONJUNCTION.APSIS_GAP(10,0.1,15,0.1) | 2.50000000000
=CONJUNCTION.ENCOUNTER_DURATION(3,2,5) | 4.00000000000
=CONJUNCTION.PRINCIPAL_2D(-1,0,1) | #NUM!: sxx: must be finite and at least 0
Wrapper dispatch failure (unknown function) | #VALUE!: unknown function name
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/conjunction.js";
import { call, setEngine } from "../src/engine.ts";
import {
  apsis_gap,
  encounter_duration,
  normal_interval,
  normal_quantile,
  principal_2d,
} from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm) throw new Error("usage: example.ts <ricemath_conjunction_wasm.wasm>");
const module = await load(readFileSync(wasm));
setEngine(module);

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const format = (x: number): string => x.toPrecision(12);
    const text =
      typeof value === "number"
        ? format(value)
        : value.map((row: number[]): string => row.map(format).join(", ")).join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Value (12 significant digits) or error with hover message");
cell("=CONJUNCTION.PRINCIPAL_2D(4,0,1)", (): number[][] => principal_2d(4, 0, 1));
cell("=CONJUNCTION.NORMAL_INTERVAL(-1,1)", (): number => normal_interval(-1, 1));
cell("=CONJUNCTION.NORMAL_QUANTILE(0.975)", (): number => normal_quantile(0.975));
cell("=CONJUNCTION.APSIS_GAP(10,0.1,15,0.1)", (): number => apsis_gap(10, 0.1, 15, 0.1));
cell("=CONJUNCTION.ENCOUNTER_DURATION(3,2,5)", (): number => encounter_duration(3, 2, 5));
cell("=CONJUNCTION.PRINCIPAL_2D(-1,0,1)", (): number[][] => principal_2d(-1, 0, 1));
// Exercise a wrapper dispatch failure through the same Excel error mapping.
cell("Wrapper dispatch failure (unknown function)", (): number[][] =>
  call((): number[][] => [module.f64.call("unknown", [])]),
);
```

## Functions

Every name has the prefix `CONJUNCTION.`. Use one length unit L and one time unit t. Velocities use L/t, covariance entries L^2, and angles use radians.
A probability has no unit. A name in the table links to its section.

A record argument (`e`, `s`, `c`, `dr`, `dv`, `axes`) is a row or a column of numbers, or an array constant such as `{1,0,2,0,2}`. A limit of 5, 6 or 3 numbers applies.
The Office add-in dispatch accepts the wrapper records and vectors; worksheet range conversion needs a check in your Excel host. The XLL accepts ranges.
A row result spills to the right and a column result spills down. Keep those cells empty.

| Function | Call | What it does |
| --- | --- | --- |
| [apsis_gap](#apsis_gap) | `=CONJUNCTION.APSIS_GAP(a1, e1, a2, e2)` | Tells you if the orbits of two objects can be at the same height at all. |
| [closest_approach](#closest_approach) | `=CONJUNCTION.CLOSEST_APPROACH(s1, s2)` | Tells you when two objects come closest and how close they get. |
| [cov_inertial_to_rtn](#cov_inertial_to_rtn) | `=CONJUNCTION.COV_INERTIAL_TO_RTN(s, c)` | Turns an uncertainty table from inertial axes into the radial, transverse and normal (RTN) axes of one object. |
| [cov_rtn_to_inertial](#cov_rtn_to_inertial) | `=CONJUNCTION.COV_RTN_TO_INERTIAL(s, c)` | Turns an uncertainty table from the radial, transverse and normal (RTN) axes of one object into inertial axes. |
| [ellipsoid_duration](#ellipsoid_duration) | `=CONJUNCTION.ELLIPSOID_DURATION(dr, dv, axes)` | Tells you how long a straight path stays inside an ellipsoid around an object. |
| [ellipsoid_entry_exit](#ellipsoid_entry_exit) | `=CONJUNCTION.ELLIPSOID_ENTRY_EXIT(dr, dv, axes)` | Gives the times when a straight path enters and leaves an ellipsoid around an object. |
| [encounter_duration](#encounter_duration) | `=CONJUNCTION.ENCOUNTER_DURATION(miss, speed, d)` | Tells you how long two objects stay inside a screening sphere around one of them. |
| [encounter_frame](#encounter_frame) | `=CONJUNCTION.ENCOUNTER_FRAME(s1, s2)` | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. |
| [encounter_plane](#encounter_plane) | `=CONJUNCTION.ENCOUNTER_PLANE(s1, s2, c1, c2)` | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. |
| [encounter_plane_rtn](#encounter_plane_rtn) | `=CONJUNCTION.ENCOUNTER_PLANE_RTN(s1, s2, c1_rtn, c2_rtn)` | Like `encounter_plane`, but each uncertainty table is given in the RTN axes of its own object. |
| [mahalanobis_2d](#mahalanobis_2d) | `=CONJUNCTION.MAHALANOBIS_2D(e)` | Tells you how far the miss point is from the centre, counted in units of the uncertainty. |
| [mahalanobis_3d](#mahalanobis_3d) | `=CONJUNCTION.MAHALANOBIS_3D(r1, r2, c1, c2)` | Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. |
| [mahalanobis_3d_combined](#mahalanobis_3d_combined) | `=CONJUNCTION.MAHALANOBIS_3D_COMBINED(r, c)` | Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. |
| [mahalanobis_3d_tail](#mahalanobis_3d_tail) | `=CONJUNCTION.MAHALANOBIS_3D_TAIL(d)` | Tells you the chance that a normal error in three dimensions is at least `d` standard deviations long. |
| [miss_vector_rtn](#miss_vector_rtn) | `=CONJUNCTION.MISS_VECTOR_RTN(s1, s2)` | Gives the miss vector at the time of the states, on the radial, transverse and normal (RTN) axes of the first object. |
| [normal_centred](#normal_centred) | `=CONJUNCTION.NORMAL_CENTRED(centre, half)` | Tells you how much of a bell curve lies within a given distance of a centre. |
| [normal_interval](#normal_interval) | `=CONJUNCTION.NORMAL_INTERVAL(lo, hi)` | Tells you how much of a bell curve lies between two values. |
| [normal_quantile](#normal_quantile) | `=CONJUNCTION.NORMAL_QUANTILE(p)` | Gives the number of standard deviations below which a normal value falls with probability `p`. |
| [normal_upper_quantile](#normal_upper_quantile) | `=CONJUNCTION.NORMAL_UPPER_QUANTILE(q)` | Gives the number of standard deviations above which a normal value falls with probability `q`. |
| [normal_upper_tail](#normal_upper_tail) | `=CONJUNCTION.NORMAL_UPPER_TAIL(x)` | Gives the probability that a normal value is more than `x` standard deviations above the mean. |
| [pc_chan](#pc_chan) | `=CONJUNCTION.PC_CHAN(e, r)` | Gives the chance of a hit with a series. |
| [pc_dilution_scales](#pc_dilution_scales) | `=CONJUNCTION.PC_DILUTION_SCALES(e, r, threshold)` | Gives the two scale factors of the uncertainty at which the collision probability equals a chosen threshold. |
| [pc_equal_area_square](#pc_equal_area_square) | `=CONJUNCTION.PC_EQUAL_AREA_SQUARE(e, r)` | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. |
| [pc_foster](#pc_foster) | `=CONJUNCTION.PC_FOSTER(e, r)` | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. |
| [pc_max_major_axis](#pc_max_major_axis) | `=CONJUNCTION.PC_MAX_MAJOR_AXIS(e, r)` | Gives the largest collision probability when the uncertainty grows along its longest axis. |
| [pc_max_orientation_scale](#pc_max_orientation_scale) | `=CONJUNCTION.PC_MAX_ORIENTATION_SCALE(e, r)` | Gives the largest collision probability over the turn of the uncertainty and its scale. |
| [pc_max_small_radius](#pc_max_small_radius) | `=CONJUNCTION.PC_MAX_SMALL_RADIUS(e, r)` | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. |
| [pc_monte_carlo](#pc_monte_carlo) | `=CONJUNCTION.PC_MONTE_CARLO(relative, covariance, r, alpha, normals)` | Estimates the chance of a hit by counting hits among draws that you supply. |
| [pc_orientation_bounds](#pc_orientation_bounds) | `=CONJUNCTION.PC_ORIENTATION_BOUNDS(e, r)` | Gives the lowest and the highest collision probability when the uncertainty is turned to any direction. |
| [pc_small_radius](#pc_small_radius) | `=CONJUNCTION.PC_SMALL_RADIUS(e, r)` | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. |
| [pc_small_radius_scaled](#pc_small_radius_scaled) | `=CONJUNCTION.PC_SMALL_RADIUS_SCALED(e, r, k)` | Gives the small-radius collision probability when the uncertainty is multiplied by a scale factor. |
| [principal_2d](#principal_2d) | `=CONJUNCTION.PRINCIPAL_2D(sxx, sxy, syy)` | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. |
| [relative_state_rtn](#relative_state_rtn) | `=CONJUNCTION.RELATIVE_STATE_RTN(s1, s2)` | Gives the position and the velocity of the second object, as seen from the first object, on the radial, transverse and normal (RTN) axes of the first object. |
| [rtn_frame](#rtn_frame) | `=CONJUNCTION.RTN_FRAME(s)` | Gives the radial, transverse and normal axes of an object. |

### apsis_gap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Call:** `=CONJUNCTION.APSIS_GAP(a1, e1, a2, e2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a1` | cell with a number | `L` | Semi-major axis of orbit 1. | Finite. Above 0. |
| `e1` | cell with a number | none | Eccentricity of orbit 1. | At least 0 and below 1. |
| `a2` | cell with a number | `L` | Semi-major axis of orbit 2. | Finite. Above 0. |
| `e2` | cell with a number | none | Eccentricity of orbit 2. | At least 0 and below 1. |

**Result:** Radial gap between the two orbit shells, in `L`. A positive value means the shells do not overlap.

**Errors:**

- `#NUM!` with the hover text `a1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.APSIS_GAP(7000, 0.01, 8000, 0.02)
770
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### closest_approach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Call:** `=CONJUNCTION.CLOSEST_APPROACH(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `t` (time of closest approach in `t`; negative if the objects already move apart), `miss` (smallest distance in `L`), `speed` (relative speed in `L/t`). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.CLOSEST_APPROACH({7000,0,0,0,7.5,0}, {7000.2,0.5,0.1,0,-7.4,0.3})
0.033408374606, 0.228275842837, 14.9030198282
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### cov_inertial_to_rtn

**In plain words:** Turns an uncertainty table from inertial axes into the radial, transverse and normal (RTN) axes of one object. Use it when you want to see the uncertainty along the orbit.

**Call:** `=CONJUNCTION.COV_INERTIAL_TO_RTN(s, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. For a frame, the position and the angular momentum are not zero. |
| `c` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. |

**Result:** The six covariance entries `xx, xy, xz, yy, yz, zz` in `L^2`, on the RTN axes. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.COV_INERTIAL_TO_RTN({7000,0,0,0,7.5,0}, {0.04,0,0,0.09,0,0.01})
0.04, 0, 0, 0.09, 0, 0.01
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It rotates the covariance with the RTN axes that the state defines.

### cov_rtn_to_inertial

**In plain words:** Turns an uncertainty table from the radial, transverse and normal (RTN) axes of one object into inertial axes. Use it when another tool gives the uncertainty in RTN axes.

**Call:** `=CONJUNCTION.COV_RTN_TO_INERTIAL(s, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. For a frame, the position and the angular momentum are not zero. |
| `c` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. |

**Result:** The six covariance entries `xx, xy, xz, yy, yz, zz` in `L^2`, on the inertial axes. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.COV_RTN_TO_INERTIAL({7000,0,0,0,7.5,0}, {0.04,0,0,0.09,0,0.01})
0.04, 0, 0, 0.09, 0, 0.01
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It rotates the covariance with the transpose of the RTN axes that the state defines.

### ellipsoid_duration

**In plain words:** Tells you how long a straight path stays inside an ellipsoid around an object. Use it to find the time of an encounter with an uncertainty shape.

**Call:** `=CONJUNCTION.ELLIPSOID_DURATION(dr, dv, axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dr` | 3 numbers in a row or a column, or an array like `{1,2,3}` | `L` | Relative position `[x; y; z]`. | Finite. |
| `dv` | 3 numbers in a row or a column, or an array like `{1,2,3}` | `L/t` | Relative velocity `[x; y; z]`. | Finite. Not zero. |
| `axes` | 3 numbers in a row or a column, or an array like `{1,2,3}` | `L` | Semi-axes of the ellipsoid. | Finite. Each above 0. |

**Result:** Time inside the ellipsoid, in `t`. It is zero for a miss or a touch.

**Errors:**

- `#NUM!` with the hover text `dr: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.ELLIPSOID_DURATION({-10,0,0}, {1,0,0}, {2,3,4})
4
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It takes the difference of the two times where the straight path meets the ellipsoid surface.

### ellipsoid_entry_exit

**In plain words:** Gives the times when a straight path enters and leaves an ellipsoid around an object. Use it to know when an encounter starts and ends.

**Call:** `=CONJUNCTION.ELLIPSOID_ENTRY_EXIT(dr, dv, axes)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dr` | 3 numbers in a row or a column, or an array like `{1,2,3}` | `L` | Relative position `[x; y; z]`. | Finite. |
| `dv` | 3 numbers in a row or a column, or an array like `{1,2,3}` | `L/t` | Relative velocity `[x; y; z]`. | Finite. Not zero. |
| `axes` | 3 numbers in a row or a column, or an array like `{1,2,3}` | `L` | Semi-axes of the ellipsoid. | Finite. Each above 0. |

**Result:** `lo` (entry time) and `hi` (exit time), in `t`. A time can be negative. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `dr: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.ELLIPSOID_ENTRY_EXIT({-10,0,0}, {1,0,0}, {2,3,4})
8, 12
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It solves the quadratic equation of a line and an ellipsoid with the given semi-axes.

### encounter_duration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Call:** `=CONJUNCTION.ENCOUNTER_DURATION(miss, speed, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `miss` | cell with a number | `L` | Miss distance. | Finite. At least 0. |
| `speed` | cell with a number | `L/t` | Relative speed. | Finite. Above 0. |
| `d` | cell with a number | `L` | Radius of the sphere. | Finite. Above 0. |

**Result:** Time inside the sphere, in `t`. It is zero for a touch or a miss.

**Errors:**

- `#NUM!` with the hover text `miss: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.ENCOUNTER_DURATION(3, 2, 5)
4
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### encounter_frame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Call:** `=CONJUNCTION.ENCOUNTER_FRAME(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `x`, `y`, `z`: three unit vectors, each with three components. `x` is along the miss vector, `y` along the relative velocity and `z` is `x` cross `y`. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.ENCOUNTER_FRAME({7000,0,0,0,7.5,0}, {7000.2,0.5,0.1,0,-7.4,0.3})
0.876133004324, 0.00970412962917, 0.481971771582, 0, -0.999797368034, 0.0201301483497, 0.482069454264, -0.0176366873511, -0.875955471771
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### encounter_plane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Call:** `=CONJUNCTION.ENCOUNTER_PLANE(s1, s2, c1, c2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |
| `c1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. Inertial axes. |
| `c2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. Inertial axes. |

**Result:** `xm`, `zm` (miss point in the encounter plane, in `L`) and `sxx`, `sxz`, `szz` (covariance in the plane, in `L^2`). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.ENCOUNTER_PLANE({7000,0,0,0,7.5,0}, {7000.2,0.5,0.1,0,-7.4,0.3}, {0.04,0,0,0.09,0,0.01}, {0.01,0,0,0.04,0,0.01})
0.228275842837, 0, 0.0430386299525, 0.0126518824207, 0.0270059445635
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### encounter_plane_rtn

**In plain words:** Like `encounter_plane`, but each uncertainty table is given in the RTN axes of its own object. Use it when your tracking data come in RTN axes.

**Call:** `=CONJUNCTION.ENCOUNTER_PLANE_RTN(s1, s2, c1_rtn, c2_rtn)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |
| `c1_rtn` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. RTN axes of object 1. |
| `c2_rtn` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L^2` | Covariance `[xx; xy; xz; yy; yz; zz]`. | Finite. Variances at least 0. RTN axes of object 2. |

**Result:** `xm`, `zm` (miss point in the encounter plane, in `L`) and `sxx`, `sxz`, `szz` (covariance in the plane, in `L^2`). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.ENCOUNTER_PLANE_RTN({7000,0,0,0,7.5,0}, {7000.2,0.5,0.1,0,-7.4,0.3}, {0.04,0,0,0.09,0,0.01}, {0.01,0,0,0.04,0,0.01})
0.228275842837, 0, 0.043038738746, 0.0126517282601, 0.0270061462109
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It turns each covariance to inertial axes, then projects the sum on the encounter plane.

### mahalanobis_2d

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Call:** `=CONJUNCTION.MAHALANOBIS_2D(e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |

**Result:** The miss distance in standard deviations (not squared). It has no unit.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.MAHALANOBIS_2D({1,0,2,0,2})
0.707106781187
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### miss_vector_rtn

**In plain words:** Gives the miss vector at the time of the states, on the radial, transverse and normal (RTN) axes of the first object. Use it to see on which side the second object passes.

**Call:** `=CONJUNCTION.MISS_VECTOR_RTN(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `x`, `y`, `z`: the three components of the miss vector, in `L`. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.MISS_VECTOR_RTN({7000,0,0,0,7.5,0}, {7000.2,0.5,0.1,0,-7.4,0.3})
0.2, 0.0022152183701, 0.110022512382
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It subtracts the positions and rotates the difference into the RTN axes of object 1.

### pc_monte_carlo

**In plain words:** Estimates the chance of a hit by counting the sample points that fall inside the hard-body sphere. You supply the random draws, so the result repeats exactly.

**Call:** `=CONJUNCTION.PC_MONTE_CARLO(relative, covariance, r, alpha, normals)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `relative` | 6 numbers in a row or a column | `L`, `L/t` | Mean relative state `[rx; ry; rz; vx; vy; vz]`. | Finite. |
| `covariance` | 36 numbers, 6 by 6, read row by row | `L^2`, `L^2/t`, `L^2/t^2` | Relative covariance in the order rx ry rz vx vy vz. | Finite, symmetric, positive semi-definite. |
| `r` | number | `L` | Combined hard-body radius. | Finite and greater than 0. |
| `alpha` | number | none | Total error level of the two-sided confidence interval. | Between 0 and 1. |
| `normals` | range of numbers, read row by row | none | Standard normal draws, six per sample. | Finite, not empty, a multiple of six. |

**Result:** `hits`, `samples`, `pc`, `lo`, `hi`: counts, the hit fraction and the confidence bounds, all without unit. The cells spill to the right.

**Errors:**

- `#NUM!` with the hover text `name: reason` when an input breaks its limit. Correct the input named in the text.
- `#NUM!` when the covariance cannot be factored. Give a positive semi-definite covariance.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_MONTE_CARLO({0,0,0,0,1,0}, covariance, 1, 0.05, draws)
1, 3, 0.333333333333, 0, 1
```

Here `covariance` has ones on the first three diagonal cells, and `draws` holds the three samples 0 0 0 0 0 0, 2 0 0 0 0 0 and 1 0 0 0 0 0.

**Method:** It scales the draws with the Cholesky factor of the covariance, adds the mean state, finds the closest approach of each sample on a straight line and counts a hit when the miss distance is below `r`.

### mahalanobis_3d

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `=CONJUNCTION.MAHALANOBIS_3D(r1, r2, c1, c2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | 3 numbers in a row or a column | `L` | Position of object 1: x, y, z. | Finite. |
| `r2` | 3 numbers in a row or a column | `L` | Position of object 2: x, y, z. | Finite. |
| `c1` | 6 numbers | `L^2` | Covariance of object 1: xx, xy, xz, yy, yz, zz. | Finite. |
| `c2` | 6 numbers | `L^2` | Covariance of object 2: xx, xy, xz, yy, yz, zz. | Finite. The sum of `c1` and `c2` must be positive definite. |

**Result:** One number without unit: the distance in standard deviations.

**Errors:**

- `#NUM!` with the hover text `name: reason` when a part of `r1`, `r2`, `c1` or `c2` is not finite, or when the sum of `c1` and `c2` is not positive definite (the text names `c2`). Correct the input named in the text.
- `#VALUE!` when the result is above the largest value. Scale the inputs.

**Example:**

```text
=CONJUNCTION.MAHALANOBIS_3D({0,0,0}, {3,4,0}, {1,0,0,1,0,1}, {1,0,0,1,0,1})
3.53553390593
```

**Method:** It takes the difference of the positions, adds the covariances, makes a Cholesky factor of the sum and solves a triangular system. It forms no inverse.

### mahalanobis_3d_combined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `=CONJUNCTION.MAHALANOBIS_3D_COMBINED(r, c)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | 3 numbers in a row or a column | `L` | Relative position: x, y, z. | Finite. |
| `c` | 6 numbers | `L^2` | Combined covariance: xx, xy, xz, yy, yz, zz. | Finite and positive definite. |

**Result:** One number without unit: the distance in standard deviations.

**Errors:**

- `#NUM!` with the hover text `name: reason` when a part of `r` or `c` is not finite, or when `c` is not positive definite. Correct the input named in the text.
- `#VALUE!` when the result is above the largest value. Scale the inputs.

**Example:**

```text
=CONJUNCTION.MAHALANOBIS_3D_COMBINED({2,0,0}, {4,0,0,1,0,1})
1
```

**Method:** It is `mahalanobis_3d` for one combined covariance: the square root of the relative position times the inverse covariance times the relative position.

### mahalanobis_3d_tail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `=CONJUNCTION.MAHALANOBIS_3D_TAIL(d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | number | none | Distance in standard deviations. | Finite and at least 0. |

**Result:** One number from 0 to 1: the chance of a length of at least `d`.

**Errors:**

- `#NUM!` with the hover text `d: reason` when `d` is not finite or is less than 0. Correct the input.
- `#VALUE!` when `d` is above the largest value that has a result.

**Example:**

```text
=CONJUNCTION.MAHALANOBIS_3D_TAIL(2)
0.261464129949
```

**Method:** The result is `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`, the upper tail of the chi distribution with three degrees of freedom.

### normal_centred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Call:** `=CONJUNCTION.NORMAL_CENTRED(centre, half)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `centre` | cell with a number | standard deviations | Centre of the interval. | Finite. |
| `half` | cell with a number | standard deviations | Half width of the interval. | Finite. At least 0. |

**Result:** Probability that a standard normal value lies within `half` of `centre`. It has no unit.

**Errors:**

- `#NUM!` with the hover text `centre: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.NORMAL_CENTRED(0, 1)
0.682689492137
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### normal_interval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Call:** `=CONJUNCTION.NORMAL_INTERVAL(lo, hi)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lo` | cell with a number | standard deviations | Lower bound. | Not NaN. `hi` not below `lo`. Infinity is allowed. |
| `hi` | cell with a number | standard deviations | Upper bound. | Not NaN. Not below `lo`. Infinity is allowed. |

**Result:** Probability that a standard normal value lies between `lo` and `hi`. It has no unit.

**Errors:**

- `#NUM!` with the hover text `lo: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.NORMAL_INTERVAL(-1, 1)
0.682689492137
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### normal_quantile

**In plain words:** Gives the number of standard deviations below which a normal value falls with probability `p`. Use it to turn a probability into a threshold.

**Call:** `=CONJUNCTION.NORMAL_QUANTILE(p)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | cell with a number | none | Cumulative probability. | Above 0 and below 1. |

**Result:** The quantile, in standard deviations.

**Errors:**

- `#NUM!` with the hover text `p: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.NORMAL_QUANTILE(0.975)
1.95996398454
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It inverts the standard normal cumulative distribution.

### normal_upper_quantile

**In plain words:** Gives the number of standard deviations above which a normal value falls with probability `q`. Use it to turn a small tail probability into a threshold.

**Call:** `=CONJUNCTION.NORMAL_UPPER_QUANTILE(q)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | cell with a number | none | Upper-tail probability. | Above 0 and below 1. |

**Result:** The upper-tail quantile, in standard deviations.

**Errors:**

- `#NUM!` with the hover text `q: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.NORMAL_UPPER_QUANTILE(0.025)
1.95996398454
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It inverts the upper tail of the standard normal distribution.

### normal_upper_tail

**In plain words:** Gives the probability that a normal value is more than `x` standard deviations above the mean. Use it for small tail probabilities.

**Call:** `=CONJUNCTION.NORMAL_UPPER_TAIL(x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | cell with a number | standard deviations | Threshold. | Not NaN. Infinity is allowed. |

**Result:** The tail probability. It has no unit.

**Errors:**

- `#NUM!` with the hover text `x: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.NORMAL_UPPER_TAIL(1.5)
0.0668072012689
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It evaluates the upper tail of the standard normal distribution with the complementary error function.

### pc_chan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Call:** `=CONJUNCTION.PC_CHAN(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** The probability of collision. It has no unit.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_CHAN({1,0,2,0,2}, 0.5)
0.0475508946981
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### pc_dilution_scales

**In plain words:** Gives the two scale factors of the uncertainty at which the collision probability equals a chosen threshold. Use it to see how much the uncertainty must change before the risk crosses the threshold.

**Call:** `=CONJUNCTION.PC_DILUTION_SCALES(e, r, threshold)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. The miss is not zero. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |
| `threshold` | cell with a number | none | Probability threshold. | Finite. Above 0. Not above the maximum probability. |

**Result:** `lo` and `hi`: the low and the high scale, with no unit. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_DILUTION_SCALES({1,0,2,0,2}, 0.5, 0.05)
0.313564906134, 0.982147502935
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It solves for the two scales k where the small-radius probability of the scaled covariance k^2 C equals the threshold.

### pc_equal_area_square

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Call:** `=CONJUNCTION.PC_EQUAL_AREA_SQUARE(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** The probability of collision. It has no unit.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_EQUAL_AREA_SQUARE({1,0,2,0,2}, 0.5)
0.0474993931559
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### pc_foster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Call:** `=CONJUNCTION.PC_FOSTER(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** The probability of collision. It has no unit.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_FOSTER({1,0,2,0,2}, 0.5)
0.0475508946981
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### pc_max_major_axis

**In plain words:** Gives the largest collision probability when the uncertainty grows along its longest axis. Use it as a cautious upper bound.

**Call:** `=CONJUNCTION.PC_MAX_MAJOR_AXIS(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `pc` (largest small-radius probability) and `k` (scale at the maximum, no unit). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_MAX_MAJOR_AXIS({1,0,2,0,2}, 0.5)
0.05361024281, 0.707106781187
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It scales the major-axis variance and maximises the small-radius probability.

### pc_max_orientation_scale

**In plain words:** Gives the largest collision probability over the turn of the uncertainty and its scale. Use it as a cautious upper bound when you do not trust the direction of the uncertainty.

**Call:** `=CONJUNCTION.PC_MAX_ORIENTATION_SCALE(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. The miss is not zero. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `pc` (largest small-radius probability) and `k` (scale at the maximum, no unit). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_MAX_ORIENTATION_SCALE({1,0,2,0,2}, 0.5)
0.0919698602929, 0.5
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It maximises the small-radius probability over rotations and the scale k.

### pc_max_small_radius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Call:** `=CONJUNCTION.PC_MAX_SMALL_RADIUS(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. The miss is not zero. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `pc` (largest probability) and `k` (scale of the covariance at the maximum, no unit). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_MAX_SMALL_RADIUS({1,0,2,0,2}, 0.5)
0.0919698602929, 0.5
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### pc_orientation_bounds

**In plain words:** Gives the lowest and the highest collision probability when the uncertainty is turned to any direction. Use it when the direction of the uncertainty is not known well.

**Call:** `=CONJUNCTION.PC_ORIENTATION_BOUNDS(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** `lo` and `hi`: the lowest and the highest small-radius probability. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_ORIENTATION_BOUNDS({1,0,2,0,2}, 0.5)
0.048675048942, 0.048675048942
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It evaluates the small-radius probability at the two extreme orientations of the covariance.

### pc_small_radius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Call:** `=CONJUNCTION.PC_SMALL_RADIUS(e, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |

**Result:** An approximate probability of collision. It has no unit and can be more than 1 when the radius is not small.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_SMALL_RADIUS({1,0,2,0,2}, 0.5)
0.048675048942
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### pc_small_radius_scaled

**In plain words:** Gives the small-radius collision probability when the uncertainty is multiplied by a scale factor. Use it to test how the risk changes if the uncertainty is wrong.

**Call:** `=CONJUNCTION.PC_SMALL_RADIUS_SCALED(e, r, k)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | 5 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L^2` | Encounter `[xm; zm; sxx; sxz; szz]`: miss point and covariance in the encounter plane. | Finite. `sxx` and `szz` above 0. Determinant above 0. |
| `r` | cell with a number | `L` | Hard-body radius. | Finite. Above 0. |
| `k` | cell with a number | none | Scale of the standard deviations. | Finite. Above 0. |

**Result:** The approximate probability at covariance `k^2 C`. It has no unit.

**Errors:**

- `#NUM!` with the hover text `e: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PC_SMALL_RADIUS_SCALED({1,0,2,0,2}, 0.5, 2)
0.0146783291065
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It evaluates the small-radius probability with the covariance replaced by k^2 C.

### principal_2d

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Call:** `=CONJUNCTION.PRINCIPAL_2D(sxx, sxy, syy)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sxx` | cell with a number | `L^2` | Variance in x. | Finite. At least 0. |
| `sxy` | cell with a number | `L^2` | Covariance of x and y. | Finite. `sxy^2` not above `sxx * syy`. |
| `syy` | cell with a number | `L^2` | Variance in y. | Finite. At least 0. |

**Result:** `var_major` and `var_minor` (variances, in `L^2`) and `angle` (direction of the major axis, in radians, in the range from -pi/2 to pi/2). The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `sxx: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.PRINCIPAL_2D(4, 0, 1)
4, 1, 0
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### relative_state_rtn

**In plain words:** Gives the position and the velocity of the second object, as seen from the first object, on the radial, transverse and normal (RTN) axes of the first object. Use it to see the pass in the frame of the first object.

**Call:** `=CONJUNCTION.RELATIVE_STATE_RTN(s1, s2)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s2`. |
| `s2` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. Same epoch and axes as `s1`. The velocity differs from the velocity of `s1`. |

**Result:** `r` (relative position, in `L`) and `v` (relative velocity, in `L/t`), each with three components. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s1: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.RELATIVE_STATE_RTN({7000,0,0,0,7.5,0}, {7000.2,0.5,0.1,0,-7.4,0.3})
0.2, 0.5, 0.1, 0, -14.9, 0.3
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It subtracts the states and rotates both differences into the RTN axes of object 1. It makes no correction for the turn of the frame.

### rtn_frame

**In plain words:** Gives the radial, transverse and normal axes of an object. Use it to describe directions along and across the orbit.

**Call:** `=CONJUNCTION.RTN_FRAME(s)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | 6 numbers in a row or a column, or an array like `{1,2,3}` | `L`, `L/t` | Position and velocity `[rx; ry; rz; vx; vy; vz]`. | Finite. For a frame, the position and the angular momentum are not zero. |

**Result:** `x` (radial), `y` (transverse), `z` (normal): three unit vectors, each with three components. The cells spill to the right for a row and downward for a column.

**Errors:**

- `#NUM!` with the hover text `s: reason` when an input breaks its limit. Correct the input named in the text. Limits: see the table above.
- `#NUM!` when the inputs are valid but the answer is not a finite number. Change the input values.
- `#VALUE!` when the calculation does not converge. Try other values.

**Example:**

```text
=CONJUNCTION.RTN_FRAME({7000,0,0,0,7.5,0})
1, 0, 0, 0, 1, 0, 0, 0, 1
```

The result line shows the values with 12 significant digits, separated by commas.

**Method:** It builds the axes from the position and the angular momentum of the state.

## Uncertainty

Existing formulas do not change. A plain formula such as `=CONJUNCTION.NORMAL_QUANTILE(0.975)` gives the
same number as before.

Excel cannot give one name two jobs: a cell holds one number, and a measured number needs a value, a
standard deviation and a note. For this reason each function that can take measured inputs has a second
name that ends in `_U`. Its arguments are the inputs in the same order as the plain function, then one
standard deviation for each input in the same order. A record argument such as `e` takes a second range of
the same size with its five standard deviations. A standard deviation has the unit of its input. An empty
standard deviation cell counts as 0, which means an exact input.

| Plain formula | Uncertain formula |
|---|---|
| `=CONJUNCTION.NORMAL_QUANTILE(0.975)` | `=CONJUNCTION.NORMAL_QUANTILE_U(0.975, 0.001)` |
| `=CONJUNCTION.APSIS_GAP(7000, 0.001, 7100, 0.002)` | `=CONJUNCTION.APSIS_GAP_U(7000, 0.001, 7100, 0.002, 1, 0, 1, 0)` |

The result is a block with one row for each output and three columns: value, std_dev and note. The value
has the same bits as the plain result. The note is empty, or it holds the text `near_limit: input <name>`
when the input, plus or minus two standard deviations, leaves its range; the result is still complete.
An output that is not available shows `#N/A` in the first two cells and the reason in the note cell; the
other outputs stay normal. A call with one output that is not available gives an error. A negative,
infinite or NaN standard deviation shows `#NUM!`, and the message names `std_dev`.

Functions with a `_U` form:

- `CONJUNCTION.PRINCIPAL_2D_U`
- `CONJUNCTION.PC_SMALL_RADIUS_U`
- `CONJUNCTION.PC_MAX_SMALL_RADIUS_U`
- `CONJUNCTION.PC_ORIENTATION_BOUNDS_U`
- `CONJUNCTION.PC_MAX_MAJOR_AXIS_U`
- `CONJUNCTION.PC_MAX_ORIENTATION_SCALE_U`
- `CONJUNCTION.PC_SMALL_RADIUS_SCALED_U`
- `CONJUNCTION.PC_DILUTION_SCALES_U`
- `CONJUNCTION.PC_CHAN_U`
- `CONJUNCTION.NORMAL_INTERVAL_U`
- `CONJUNCTION.NORMAL_CENTRED_U`
- `CONJUNCTION.NORMAL_UPPER_TAIL_U`
- `CONJUNCTION.NORMAL_UPPER_QUANTILE_U`
- `CONJUNCTION.NORMAL_QUANTILE_U`
- `CONJUNCTION.PC_FOSTER_U`
- `CONJUNCTION.APSIS_GAP_U`
- `CONJUNCTION.ENCOUNTER_DURATION_U`
- `CONJUNCTION.PC_EQUAL_AREA_SQUARE_U`
- `CONJUNCTION.CLOSEST_APPROACH_U`
- `CONJUNCTION.ENCOUNTER_FRAME_U`
- `CONJUNCTION.RTN_FRAME_U`
- `CONJUNCTION.COV_RTN_TO_INERTIAL_U`
- `CONJUNCTION.COV_INERTIAL_TO_RTN_U`
- `CONJUNCTION.ENCOUNTER_PLANE_U`
- `CONJUNCTION.ENCOUNTER_PLANE_RTN_U`
- `CONJUNCTION.RELATIVE_STATE_RTN_U`
- `CONJUNCTION.MISS_VECTOR_RTN_U`
- `CONJUNCTION.MAHALANOBIS_2D_U`
- `CONJUNCTION.ELLIPSOID_ENTRY_EXIT_U`
- `CONJUNCTION.ELLIPSOID_DURATION_U`

The 12 geometry forms take the same arguments as the plain function, then one standard deviation
argument for each input, in the same shape: a state gives the standard deviations of `r` and `v`, a
covariance gives the standard deviations of its six numbers and a vector gives three. An empty cell
counts as 0. A frame has nine rows (x, y, z in order). There is no correlation input. For the Jacobian
and the output covariance, use the JavaScript package (`docs/wasm.md`).

No `_U` form exists for `PC_MONTE_CARLO`: it takes a list of normal draws from the caller and the
library has no propagation for it.

## Errors

A failed calculation shows an Excel error in the cell.

| Failure | Cell | Cause and fix |
| --- | --- | --- |
| `invalid_input` | `#NUM!` | An input breaks a limit. The hover text names the input. Correct it. |
| `no_value` | `#NUM!` | The inputs are valid but there is no finite result. Change the values. |
| `no_convergence` and every other kind, including `bad_call` | `#VALUE!` | The calculation did not finish, or the call is wrong. Try other values. |

The hover message is `input: reason` when an input name is present, otherwise just the reason.
For example, a negative `sxx` in `PRINCIPAL_2D` gives `#NUM!` and the text `sxx: must be finite and at least 0`.
`#N/A` is not given by the current mapping. A JavaScript error that is not mapped, or a wasm trap, passes through with no guaranteed cell error.

## Number types

The Office add-in uses double precision (`f64`) only; every cell value is a double.
The XLL also gives double results. Single precision (`f32`) exists in the Rust core and the C library, but no worksheet function uses it.
A cell holds a number. Text, empty cells and booleans in an input range are not numbers: they give `#VALUE!` or `#NUM!`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json) compares the Rust results with reference values from mpmath at 60 digits, with numpy and scipy cross-checks.
The largest error in the report is 0.81. It is the absolute error divided by the machine epsilon times a scale.
It is not a relative error and not an ULP count.
The report covers the 14 functions of the Rust crate root. It does not give an error bound for every input.
The gateway keeps the bits of the Rust results: its test compares each native result with the Rust stream.
The report does not compare the results with another conjunction tool.

The batch functions are in the Rust library only.

### mahalanobis_3d

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `=CONJUNCTION.MAHALANOBIS_3D(r1, r2, c1, c2)`. `r1` and `r2` are 3 numbers in a row or column; `c1` and `c2` are 6 numbers (xx, xy, xz, yy, yz, zz).

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1 (xx, xy, xz, yy, yz, zz), in `L^2`. Finite.
- `c2`: Position covariance of object 2, in `L^2`. Finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and two unit covariances it is `5 / sqrt(2)`, about 3.5355339059.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the input), or `c1 + c2` is not positive definite (the error names `c2`), or the result is above the largest value of the type.

**Errors:** `#NUM!` with the hover text `name: reason` when an input breaks its limit, or when the answer is not a finite number.

### mahalanobis_3d_combined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `=CONJUNCTION.MAHALANOBIS_3D_COMBINED(r, c)`.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance (xx, xy, xz, yy, yz, zz), in `L^2`. Finite and positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and the unit covariance it is 5.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the error names the input), or the result is above the largest value of the type.

**Errors:** `#NUM!` with the hover text `name: reason` when an input breaks its limit, or when the answer is not a finite number.

### mahalanobis_3d_tail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `=CONJUNCTION.MAHALANOBIS_3D_TAIL(d)`.

**Inputs:**
- `d`: Distance in standard deviations, no unit. Finite and at least 0.

**Result:** A number from 0 to 1 without unit: the chance of a length of at least `d`. It is about 0.2614641299 for `d = 2`. It is not a collision probability.

**It fails when:** `d` is not finite or is less than 0 (the error names `d`).

**Errors:** `#NUM!` with the hover text `name: reason` when an input breaks its limit, or when the answer is not a finite number.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

## Release notes

This language has no release in a package registry. Its notes are:

- MATLAB and Octave: 30 functions and `version`, in double and single precision, through one MEX gateway.
  Build it from a checkout. It is not on Octave Forge or MATLAB File Exchange.
- Excel: an Office add-in and a native XLL, both from a checkout. Neither is in a store.

Other releases: Rust 0.1.1 (2026-12-08), Python 0.1.1 (2026-12-12), JavaScript 0.1.1 (2026-12-10).
Read the [full change log](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

If something does not work, open an issue at https://github.com/ricemath/ricemath-conjunction/issues.

## Technical notes

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and the compiled
`register.js`. After `Office.onReady`, registration fetches the wasm module beside the page,
loads it, calls `setEngine`, installs the native Excel error factory, and associates every id.
The functions call only the wrapper's `f64` members.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the
custom-function JSDoc in `excel/src/`. Its `--check` mode rejects drift. The manifest connects
that metadata, the script and the page to namespace `CONJUNCTION` with a long-lived shared runtime.
The build preserves their relative paths and copies the wrapper and wasm module.

The Rust core and wasm wrapper supply the result bits. The Node fixture replay compares all f64
results with the native Rust results, including signed zero, and checks mapped errors. No JavaScript
math implementation replaces Rust. The example rounds only its printed display to 12 significant digits.

### Build and sideload

These are owner steps, not run by the gate as a sideload workflow. The gate separately runs the
local add-in build and offline manifest checks. Use Node 22 with TypeScript stripping support,
the host tools below, and an installed Rust `wasm32-unknown-unknown` target.

1. Build the private wasm module offline and copy it to the location the add-in builder reads:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-conjunction-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm target/wasm/ricemath_conjunction_wasm.wasm
   ```

2. Put the host tools on PATH and build from the repository root:

   ```sh
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder prints a skip if the wasm file is absent; supply it before sideloading.

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a locally trusted certificate.
   Use the owner's HTTPS server. Preserve the layout: the page is
   `https://localhost:3000/excel/src/functions.html`, the script is beside it, and the metadata is
   `https://localhost:3000/excel/generated/functions.json`. These manifest URLs are sideload
   placeholders, not published service endpoints.
4. In an Excel host with CustomFunctionsRuntime and SharedRuntime support, choose
   **Insert > Add-ins > Upload My Add-in** and select the built `target/excel/dist/excel/manifest.xml`.
   Host menus and sideload availability need an owner check. Try the scalar formulas below and confirm
   their spill output and error hover messages.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check.
   It is not run by the gate. The local manifest check is not a substitute for Office validation.

Do not publish the add-in or the private npm package as part of these checks.

### Lint and tests

Install the development tools in the host prefix as a separate owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate never runs `npm install`. `RICEMATH_JS_TOOLS` can select a different host prefix.
From the repository root run:

```sh
nice -n 10 tools/gate.sh
```

The Excel gate steps check generated metadata, run `tsc --strict --noEmit` on the runtime and tests,
scan lint exceptions, run strict typescript-eslint and `prettier --check excel`, check the manifest,
run every `excel/tests/*.test.ts` with Node over the wasm module, and build `target/excel/dist`.
Missing optional host tools or the wasm target produce explicit `SKIPPED:` messages.
A successful full gate ends with `GATE GREEN`.

The only lint exception syntax is `// eslint-disable-next-line <rule> -- <reason>`.
Keep any exception on the next affected line with a concrete reason. This example needs none.

After building wasm, run the Node checks without Excel:

```sh
RICEMATH_CONJUNCTION_WASM="$PWD/target/wasm/ricemath_conjunction_wasm.wasm" \
RICEMATH_CONJUNCTION_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
node --experimental-strip-types --test excel/tests/*.test.ts
```

The fixture result file is generated by the wasm step of the gate, not typed by hand.
`dispatch.test.ts` checks dispatch and error mapping; `replay.test.ts` checks native bits;
`addin.test.ts` checks metadata, manifest, build and registration. `docs.test.ts` runs the example,
compares each output line, proves a changed line reports its number, compares the source block,
and checks that this document names every generated id and the required sections.
These tests use `node:test` and need no Excel host.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
