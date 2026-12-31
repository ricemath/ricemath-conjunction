# ricemath-conjunction

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

This crate is the Rust version of the library. It calculates the geometry and the collision probability (Pc) of a spacecraft conjunction.
You supply the states and the covariances. The crate does not propagate orbits.

- `no_std` support: set `default-features = false`.
- No allocation.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- Each function accepts `f32` and `f64`.
- Transcendental functions (exp, log, erf) use `libm`.
- Licence `MIT OR Apache-2.0`.

## Install

See [worked examples](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/examples.md) for complete Rust and Python tasks.

For Ada, add `ricemath_conjunction` with `alr with ricemath_conjunction`. If the Alire index does not have this version yet, use a copy of this repository and build it from the source: see the [Ada guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) for the source steps.

For Perl, run `cpanm Math::RiceMath::Conjunction`. See the [Perl guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md).

For Rust, run this command in your project:

```sh
cargo add ricemath-conjunction
```

Or add this line to the `[dependencies]` section of your Cargo.toml:

```toml
ricemath-conjunction = "0.1"
```

- Supported Rust versions: 1.85 or newer (Rust edition 2024).
- Supported platforms: the crate is pure Rust and has no operating-system code. It works with `std` and in `no_std` programs.
- For `no_std`, use `ricemath-conjunction = { version = "0.1", default-features = false }`.
- Import what you need from the crate root, for example:

```rust
use ricemath_conjunction::{Encounter, Error, pc_foster};
```

Releases on crates.io: 0.1.0 (2026-12-07), 0.1.1 (2026-12-08) and 0.1.2 (2026-12-14).

## Quick start

This program calculates the Foster disk Pc from an encounter-plane miss point and covariance.
Lengths and the hard-body radius are in metres. Covariance entries are in square metres.
The result has no unit.

```rust
use ricemath_conjunction::{Encounter, Error, pc_foster};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let pc = pc_foster(encounter, 10.0)?;
    println!("Pc = {pc:.4e}");
    Ok(())
}
```

```text
Pc = 1.7345e-3
```

If you start from two states and their position covariances, call [`encounter_plane`](#encounter_plane) first.

This program shows an error. The radius is not above 0, so the function gives `InvalidInput` and no value.

```rust
use ricemath_conjunction::{Encounter, pc_foster};

fn main() {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    match pc_foster(encounter, -1.0) {
        Ok(pc) => println!("Pc = {pc:.4e}"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input r: must be finite and greater than 0
```

## Functions

### Number types

Each plain function `name` takes `f64`. Its `name_f32` form takes `f32` and rounds the result once. Its `name_u` form takes measured numbers. Its `name_ratio` form takes integers and exact ratios. A ratio result is exact when the function has an exact formula in [the number forms list](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/number-forms.tsv); otherwise it rounds each ratio once to `f64` and returns the plain result. A 64-bit integer that `f64` cannot hold is an error, never rounded.

For example, `apsis_gap(1.0_f64, 0.0, 4.0, 0.0)` returns `Ok(3.0)`; `apsis_gap_f32(1.0_f32, 0.0, 4.0, 0.0)` returns `Ok(3.0_f32)`; `apsis_gap_u` with those four values wrapped in `Measured::exact` returns value `3.0` with standard deviation `0.0`; and `apsis_gap_ratio(1_i64, 0_i64, 4_i64, 0_i64)` returns `Ok(3.0)`. The list shows the forms for every function.

Relative motion is linear during the short encounter. Each function takes `f64` or `f32` numbers.
Each function returns a `Result`.

Words to know:

- **Conjunction:** a close pass of two objects in space.
- **State:** the position and the velocity (speed and direction) of one object at one time.
- **Covariance:** a table of numbers that tells how uncertain a position is. A big number means a big uncertainty.
- **Variance:** the uncertainty in one direction. It is the square of the standard deviation.
- **Standard deviation:** the usual size of the error of a measured value. It has the unit of the value.
- **Miss distance:** the smallest distance between two objects while they pass.
- **Encounter plane:** the flat plane, at right angles to the relative velocity, in which the miss happens.
- **Hard-body radius:** the radius of a sphere that holds both objects together. A hit means the centres come closer than this radius.
- **Pc:** the probability of collision. It is a number from 0 (no chance) to 1 (sure hit).
- **Mahalanobis distance:** the miss distance counted in units of the uncertainty. A value of 3 means "3 standard deviations away".
- **Eigenvalue and principal axes:** the sizes and the directions of the longest and the shortest uncertainty.
- **Eccentricity:** a number from 0 (a circle) up to, but not including, 1 (a long thin ellipse). It tells how stretched an orbit is.
- **Units `L` and `t`:** you choose one unit of length (for example metre) and one unit of time (for example second). Use the same units in all inputs.

The list below is the index. Each name links to its section.

- [`closest_approach`](#closest_approach): time and distance of closest approach.
- [`encounter_frame`](#encounter_frame): the three axes of the encounter.
- [`encounter_plane`](#encounter_plane): the miss point and the covariance in the encounter plane.
- [`principal_2d`](#principal_2d): long and short axis of an uncertainty in a plane.
- [`mahalanobis_2d`](#mahalanobis_2d): the miss distance in standard deviations.
- [`mahalanobis_3d`](#mahalanobis_3d): the miss distance in standard deviations in three dimensions.
- [`mahalanobis_3d_combined`](#mahalanobis_3d_combined): the same for one combined covariance.
- [`mahalanobis_3d_batch`](#mahalanobis_3d_batch): the same for many pairs.
- [`mahalanobis_3d_tail`](#mahalanobis_3d_tail): the normal tail probability of that distance (not a collision probability).
- [`pc_small_radius`](#pc_small_radius): fast estimate for a small hard body.
- [`pc_foster`](#pc_foster): the Pc by numerical integration over the disk.
- [`pc_chan`](#pc_chan): the Pc by a series.
- [`pc_equal_area_square`](#pc_equal_area_square): a quick estimate with a square of the same area.
- [`pc_max_small_radius`](#pc_max_small_radius): the worst Pc over all sizes of the uncertainty.
- [`normal_interval`](#normal_interval): the mass of a bell curve between two values.
- [`normal_centred`](#normal_centred): the mass of a bell curve around a centre.
- [`apsis_gap`](#apsis_gap): can two orbits share a height?.
- [`encounter_duration`](#encounter_duration): how long a pass stays inside a screening sphere.
- [`apsis_gap_batch`](#apsis_gap_batch): `apsis_gap` for many lanes in one call.
- [`encounter_duration_batch`](#encounter_duration_batch): `encounter_duration` for many lanes in one call.
- [`batch_kernel`](#batch_kernel): the name of the batch kernel.

### `closest_approach`

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Call:**

```rust
pub fn closest_approach<T: Float>(
    s1: State<T>,
    s2: State<T>,
) -> Result<Approach<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State<T>` | `L`, `L/t` | State of object 1. | All six numbers finite. |
| `s2` | `State<T>` | `L`, `L/t` | State of object 2, at the same time and in the same frame. | All six numbers finite. The velocity must differ from the velocity of `s1`. |
Fields of `State<T>`:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `r` | `[T; 3]` | `L` | Position `[x, y, z]`. |
| `v` | `[T; 3]` | `L/t` | Velocity `[vx, vy, vz]`. |

**Result:** An `Approach<T>`. The time `t` is in `t`, the miss in `L` and the relative speed in `L/t`.

Fields of `Approach<T>`:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `t` | `T` | `t` | Time of closest approach after the common time. Negative if the objects already move apart. |
| `miss` | `T` | `L` | Smallest distance. |
| `speed` | `T` | `L/t` | Relative speed. |

**Errors:**

- `InvalidInput`: a number in `s1` or `s2` is not finite. The name is `s1` or `s2`. Give finite numbers.
- `NoValue`: both velocities are equal, so there is no single closest time. Give two different velocities.

**Example:**

```rust
use ricemath_conjunction::{Error, State, closest_approach};

fn main() -> Result<(), Error> {
    let s1 = State {
        r: [7_000_000.0_f64, 0.0, 0.0],
        v: [0.0, 7_500.0, 0.0],
    };
    let s2 = State {
        r: [7_000_200.0, 3_000.0, 100.0],
        v: [0.0, -7_500.0, 0.0],
    };
    let a = closest_approach(s1, s2)?;
    println!(
        "t = {:.3} s, miss = {:.3} m, speed = {:.1} m/s",
        a.t, a.miss, a.speed
    );
    Ok(())
}
```

```text
t = 0.200 s, miss = 223.607 m, speed = 15000.0 m/s
```

**Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `encounter_frame`

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Call:**

```rust
pub fn encounter_frame<T: Float>(
    s1: State<T>,
    s2: State<T>,
) -> Result<Frame<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State<T>` | `L`, `L/t` | State of object 1. | All six numbers finite. |
| `s2` | `State<T>` | `L`, `L/t` | State of object 2, at the same time and in the same frame. | All six numbers finite. The velocity must differ from the velocity of `s1`. |

**Result:** A `Frame<T>` with three unit vectors, without unit.

Fields of `Frame<T>`:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `x` | `[T; 3]` | none | Unit vector along the miss vector. |
| `y` | `[T; 3]` | none | Unit vector along the relative velocity. |
| `z` | `[T; 3]` | none | Unit vector `x` cross `y`. The plane of `x` and `z` is the encounter plane. |

**Errors:**

- `InvalidInput`: a number in `s1` or `s2` is not finite. Give finite numbers.
- `NoValue`: both velocities are equal, or a step gives a value that is not finite. Give two different velocities.

**Example:**

```rust
use ricemath_conjunction::{Error, State, encounter_frame};

fn main() -> Result<(), Error> {
    let s1 = State {
        r: [7_000_000.0_f64, 0.0, 0.0],
        v: [0.0, 7_500.0, 0.0],
    };
    let s2 = State {
        r: [7_000_200.0, 3_000.0, 100.0],
        v: [0.0, -7_500.0, 0.0],
    };
    let f = encounter_frame(s1, s2)?;
    println!("x = {:.4?}", f.x);
    println!("y = {:.4?}", f.y);
    println!("z = {:.4?}", f.z);
    Ok(())
}
```

```text
x = [0.8944, 0.0000, 0.4472]
y = [0.0000, -1.0000, 0.0000]
z = [0.4472, 0.0000, -0.8944]
```

**Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `encounter_plane`

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Call:**

```rust
pub fn encounter_plane<T: Float>(
    s1: State<T>,
    s2: State<T>,
    c1: Cov3<T>,
    c2: Cov3<T>,
) -> Result<Encounter<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State<T>` | `L`, `L/t` | State of object 1. | All six numbers finite. |
| `s2` | `State<T>` | `L`, `L/t` | State of object 2, at the same time and in the same frame. | All six numbers finite. The velocity must differ from the velocity of `s1`. |
| `c1` | `Cov3<T>` | `L²` | Position covariance of object 1, in the frame of its state. | Finite entries. Diagonal at least 0. Each 2 x 2 principal minor at least 0. |
| `c2` | `Cov3<T>` | `L²` | Position covariance of object 2. | The same rules as `c1`. |
Fields of `Cov3<T>`, the 3 x 3 position covariance (a table that tells how uncertain a position is):

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `xx`, `yy`, `zz` | `T` | `L²` | Variances along the three axes. |
| `xy`, `xz`, `yz` | `T` | `L²` | Covariances of the pairs of axes. |

**Result:** An `Encounter<T>`: the miss point `xm`, `zm` in `L` and the combined covariance `sxx`, `sxz`, `szz` in `L²`.

Fields of `Encounter<T>`, the miss point and the covariance in the encounter plane:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `xm`, `zm` | `T` | `L` | Miss point in the encounter plane. |
| `sxx`, `szz` | `T` | `L²` | Variances along `x` and `z`. |
| `sxz` | `T` | `L²` | Covariance of `x` and `z`. |

**Errors:**

- `InvalidInput`: a state or a covariance is not valid. The name is `s1`, `s2`, `c1` or `c2`. Correct that input.
- `NoValue`: both velocities are equal, or a result is not finite. Give two different velocities.
- A covariance of zero is accepted here. The probability functions then reject the result.

**Example:**

```rust
use ricemath_conjunction::{Cov3, Error, State, encounter_plane};

fn main() -> Result<(), Error> {
    let s1 = State {
        r: [7_000_000.0_f64, 0.0, 0.0],
        v: [0.0, 7_500.0, 0.0],
    };
    let s2 = State {
        r: [7_000_200.0, 3_000.0, 100.0],
        v: [0.0, -7_500.0, 0.0],
    };
    let c1 = Cov3 {
        xx: 2_500.0,
        xy: 0.0,
        xz: 0.0,
        yy: 40_000.0,
        yz: 0.0,
        zz: 2_500.0,
    };
    let c2 = c1;
    let e = encounter_plane(s1, s2, c1, c2)?;
    println!("miss point: xm = {:.3} m, zm = {:.3} m", e.xm, e.zm);
    println!(
        "covariance: sxx = {:.1}, sxz = {:.1}, szz = {:.1} m^2",
        e.sxx, e.sxz, e.szz
    );
    Ok(())
}
```

```text
miss point: xm = 223.607 m, zm = 0.000 m
covariance: sxx = 5000.0, sxz = 0.0, szz = 5000.0 m^2
```

**Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### `principal_2d`

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Call:**

```rust
pub fn principal_2d<T: Float>(
    sxx: T,
    sxy: T,
    syy: T,
) -> Result<Principal2<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sxx` | `T` | `L²` | Variance along the first axis. | Finite and at least 0. |
| `sxy` | `T` | `L²` | Covariance of the two axes. | Finite. `sxy²` at most `sxx * syy`. |
| `syy` | `T` | `L²` | Variance along the second axis. | Finite and at least 0. |

**Result:** A `Principal2<T>`.

Fields of `Principal2<T>`:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `var_major` | `T` | `L²` | The larger eigenvalue (the variance along the long axis). |
| `var_minor` | `T` | `L²` | The smaller eigenvalue. At least 0. |
| `angle` | `T` | rad | Direction of the long axis, above -pi/2 and up to pi/2. |

**Errors:**

- `InvalidInput`: `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy²` is more than `sxx * syy`. The name is the input. Correct that input.
- `NoValue`: a result is too large for the number type. Scale the inputs.
- Zero and singular matrices are accepted.

**Example:**

```rust
use ricemath_conjunction::{Error, principal_2d};

fn main() -> Result<(), Error> {
    let p = principal_2d(10_000.0_f64, 2_000.0, 6_000.0)?;
    println!(
        "major = {:.1}, minor = {:.1}, angle = {:.4} rad",
        p.var_major, p.var_minor, p.angle
    );
    Ok(())
}
```

```text
major = 10828.4, minor = 5171.6, angle = 0.3927 rad
```

**Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `mahalanobis_2d`

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Call:**

```rust
pub fn mahalanobis_2d<T: Float>(e: Encounter<T>) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter<T>` | `L`, `L²` | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` above 0. `sxx * szz - sxz²` above 0. |

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**Errors:**

- `InvalidInput`: a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the name is `sxz`). Correct the field.
- `NoValue`: the result is not finite. Scale the inputs.

**Example:**

```rust
use ricemath_conjunction::{Encounter, Error, mahalanobis_2d};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let d = mahalanobis_2d(encounter)?;
    println!("distance = {d:.4} standard deviations");
    Ok(())
}
```

```text
distance = 1.6421 standard deviations
```

**Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### `pc_small_radius`

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Call:**

```rust
pub fn pc_small_radius<T: Float>(
    e: Encounter<T>,
    r: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter<T>` | `L`, `L²` | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` above 0. `sxx * szz - sxz²` above 0. |
| `r` | `T` | `L` | Hard-body radius. | Finite and above 0. |

**Result:** The probability of collision, a number of type `T` without unit. The value can be more than 1 outside the small-radius case.

**Errors:**

- `InvalidInput`: a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the name is `sxz`), or `r` is not finite and above 0 (the name is `r`). Correct that input.
- `NoValue`: the result is not finite. Scale the inputs.

**Example:**

```rust
use ricemath_conjunction::{Encounter, Error, pc_small_radius};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let pc = pc_small_radius(encounter, 10.0)?;
    println!("Pc = {pc:.4e}");
    Ok(())
}
```

```text
Pc = 1.7352e-3
```

**Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### `pc_foster`

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Call:**

```rust
pub fn pc_foster<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter<T>` | `L`, `L²` | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` above 0. `sxx * szz - sxz²` above 0. |
| `r` | `T` | `L` | Hard-body radius. | Finite and above 0. |

**Result:** The probability of collision, a number of type `T` without unit. It is from 0 to 1.

**Errors:**

- `InvalidInput`: a field of `e` is not valid (the name is the field, `sxz` for the determinant) or `r` is not valid. Correct that input.
- `NoValue`: the smaller standard deviation is zero, or a value is not finite. Scale the inputs.
- `NoConvergence`: the numerical integration does not converge within 10 refinements. Check the inputs for extreme values.

**Example:**

```rust
use ricemath_conjunction::{Encounter, Error, pc_foster};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let pc = pc_foster(encounter, 10.0)?;
    println!("Pc = {pc:.4e}");
    Ok(())
}
```

```text
Pc = 1.7345e-3
```

**Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `pc_chan`

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Call:**

```rust
pub fn pc_chan<T: Float>(e: Encounter<T>, r: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter<T>` | `L`, `L²` | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` above 0. `sxx * szz - sxz²` above 0. |
| `r` | `T` | `L` | Hard-body radius. | Finite and above 0. |

**Result:** The probability of collision, a number of type `T` without unit.

**Errors:**

- `InvalidInput`: a field of `e` is not valid (the name is the field, `sxz` for the determinant) or `r` is not valid. Correct that input.
- `NoValue`: a value is not finite. Scale the inputs.
- `NoConvergence`: the series needs more than 100000 terms, or the mixture needs more than 2^20 terms. Use `pc_foster` for this case.

**Example:**

```rust
use ricemath_conjunction::{Encounter, Error, pc_chan};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let pc = pc_chan(encounter, 10.0)?;
    println!("Pc = {pc:.4e}");
    Ok(())
}
```

```text
Pc = 1.7372e-3
```

**Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `pc_equal_area_square`

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Call:**

```rust
pub fn pc_equal_area_square<T: Float>(
    e: Encounter<T>,
    r: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter<T>` | `L`, `L²` | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` above 0. `sxx * szz - sxz²` above 0. |
| `r` | `T` | `L` | Hard-body radius. | Finite and above 0. |

**Result:** The probability of collision, a number of type `T` without unit.

**Errors:**

- `InvalidInput`: a field of `e` is not valid (the name is the field, `sxz` for the determinant) or `r` is not valid. Correct that input.
- `NoValue`: the smaller standard deviation is zero, or a value is not finite. Scale the inputs.

**Example:**

```rust
use ricemath_conjunction::{Encounter, Error, pc_equal_area_square};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let pc = pc_equal_area_square(encounter, 10.0)?;
    println!("Pc = {pc:.4e}");
    Ok(())
}
```

```text
Pc = 1.7345e-3
```

**Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `pc_max_small_radius`

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Call:**

```rust
pub fn pc_max_small_radius<T: Float>(
    e: Encounter<T>,
    r: T,
) -> Result<PcMax<T>, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter<T>` | `L`, `L²` | Miss point and covariance in the encounter plane. | All fields finite. `sxx` and `szz` above 0. `sxx * szz - sxz²` above 0. |
| `r` | `T` | `L` | Hard-body radius. | Finite and above 0. |

**Result:** A `PcMax<T>`.

Fields of `PcMax<T>`:

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `pc` | `T` | none | The largest small-radius probability. |
| `k` | `T` | none | The factor of the standard deviations where it happens. |

**Errors:**

- `InvalidInput`: a field of `e` is not valid (the name is the field, `sxz` for the determinant) or `r` is not valid. Correct that input.
- `NoValue`: the miss is zero, or the result is not finite. Give a miss above 0.

**Example:**

```rust
use ricemath_conjunction::{Encounter, Error, pc_max_small_radius};

fn main() -> Result<(), Error> {
    let encounter = Encounter {
        xm: 150.0_f64,
        zm: 80.0,
        sxx: 10_000.0,
        sxz: 2_000.0,
        szz: 6_000.0,
    };
    let m = pc_max_small_radius(encounter, 10.0)?;
    println!("largest Pc = {:.4e} at k = {:.4}", m.pc, m.k);
    Ok(())
}
```

```text
largest Pc = 1.8232e-3 at k = 1.1611
```

**Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### `normal_interval`

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Call:**

```rust
pub fn normal_interval<T: Float>(lo: T, hi: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lo` | `T` | standard deviations | Lower bound. | Not NaN. Can be minus infinity. |
| `hi` | `T` | standard deviations | Upper bound. | Not NaN. At least `lo`. Can be plus infinity. |

**Result:** The probability, a number of type `T` from 0 to 1. Equal bounds give 0.

**Errors:**

- `InvalidInput`: `lo` or `hi` is NaN, or `hi` is less than `lo`. The name is the input. Correct that input.

**Example:**

```rust
use ricemath_conjunction::{Error, normal_interval};

fn main() -> Result<(), Error> {
    let p = normal_interval(-1.0_f64, 1.0)?;
    println!("P(-1 <= Z <= 1) = {p:.6}");
    Ok(())
}
```

```text
P(-1 <= Z <= 1) = 0.682689
```

**Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `normal_centred`

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Call:**

```rust
pub fn normal_centred<T: Float>(centre: T, half: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `centre` | `T` | standard deviations | Middle of the range. | Finite. |
| `half` | `T` | standard deviations | Half width of the range. | Finite and at least 0. |

**Result:** The probability, a number of type `T` from 0 to 1.

**Errors:**

- `InvalidInput`: `centre` is not finite, or `half` is not finite or is less than 0. The name is the input. Correct that input.

**Example:**

```rust
use ricemath_conjunction::{Error, normal_centred};

fn main() -> Result<(), Error> {
    let p = normal_centred(0.5_f64, 1.5)?;
    println!("P(-1 <= Z <= 2) = {p:.6}");
    Ok(())
}
```

```text
P(-1 <= Z <= 2) = 0.818595
```

**Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `apsis_gap`

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Call:**

```rust
pub fn apsis_gap<T: Float>(
    a1: T,
    e1: T,
    a2: T,
    e2: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `T` | `L` | Semi-major axis of orbit 1 (half the length of the long axis). | Finite and above 0. |
| `e1` | `T` | none | Eccentricity of orbit 1. | At least 0 and below 1. |
| `a2` | `T` | `L` | Semi-major axis of orbit 2. | Finite and above 0. |
| `e2` | `T` | none | Eccentricity of orbit 2. | At least 0 and below 1. |

**Result:** The gap between the two height ranges, a number of type `T` in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**Errors:**

- `InvalidInput`: an axis is not finite or not above 0, or an eccentricity is not finite, is less than 0 or is 1 or more. The name is the input. Correct that input.
- `NoValue`: the gap is not finite. Scale the inputs.

**Example:**

```rust
use ricemath_conjunction::{Error, apsis_gap};

fn main() -> Result<(), Error> {
    let gap = apsis_gap(7_000_000.0_f64, 0.001, 7_400_000.0, 0.01)?;
    println!("gap = {gap:.1} m");
    Ok(())
}
```

```text
gap = 319000.0 m
```

**Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `encounter_duration`

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Call:**

```rust
pub fn encounter_duration<T: Float>(
    miss: T,
    speed: T,
    d: T,
) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `miss` | `T` | `L` | Miss distance. | Finite and at least 0. |
| `speed` | `T` | `L/t` | Relative speed. | Finite and above 0. |
| `d` | `T` | `L` | Radius of the screening sphere (not the diameter). | Finite and above 0. |

**Result:** The time inside the sphere, a number of type `T` in `t`. It is 0 when `miss` is `d` or more.

**Errors:**

- `InvalidInput`: `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not above 0. The name is the input. Correct that input.
- `NoValue`: the result is not finite. Scale the inputs.

**Example:**

```rust
use ricemath_conjunction::{Error, encounter_duration};

fn main() -> Result<(), Error> {
    let t = encounter_duration(200.0_f64, 14_000.0, 1_000.0)?;
    println!("time inside the sphere = {t:.4} s");
    Ok(())
}
```

```text
time inside the sphere = 0.1400 s
```

**Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `apsis_gap_batch`

**In plain words:** Height gap of many orbit pairs in one call.

**Call:** `apsis_gap_batch(a1, e1, a2, e2, out) -> Result<(), BatchError>`

**Inputs:** slices as in `apsis_gap`, all of the length of `out`.

**Result:** Each lane holds the result or error of `apsis_gap`, with the same bits.

**Errors:** `BatchError` if a slice length differs. Nothing is written.

**Example:** See the Rust docs of `apsis_gap_batch`.

**Method:** It calls `apsis_gap` for each lane, in chunks of at most 64 lanes.

### `encounter_duration_batch`

**In plain words:** Time inside a screening sphere for many passes in one call.

**Call:** `encounter_duration_batch(miss, speed, d, out) -> Result<(), BatchError>`

**Inputs:** slices as in `encounter_duration`, all of the length of `out`.

**Result:** Each lane holds the result or error of `encounter_duration`, with the same bits.

**Errors:** `BatchError` if a slice length differs. Nothing is written.

**Example:** See the Rust docs of `encounter_duration_batch`.

**Method:** It calls `encounter_duration` for each lane, in chunks of at most 64 lanes.

### `batch_kernel`

**In plain words:** The name of the batch kernel: `scalar`, `avx2` or `neon`.

**Call:** `batch_kernel() -> &'static str`

**Inputs:** none.

**Result:** The text `scalar`, `avx2` or `neon`.

**Errors:** none.

**Example:** See the Rust docs of `batch_kernel`.

**Method:** It checks the enabled runtime kernel: AVX2 first, then NEON, and returns `scalar` if neither is available or scalar is forced.
## Distance in three dimensions

These functions give the miss distance in standard deviations when you have two positions and their 3 x 3 covariances, with no encounter frame. They also give the chance that a normal error in three dimensions is at least that far. Use them to screen pairs before a collision-probability run.

### `mahalanobis_3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:**

```rust
pub fn mahalanobis_3d<T: Float>(r1: [T; 3], r2: [T; 3], c1: Cov3<T>, c2: Cov3<T>) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | `[T; 3]` | L | Position of object 1. | Finite. |
| `r2` | `[T; 3]` | L | Position of object 2. | Finite. |
| `c1` | `Cov3<T>` | L² | Position covariance of object 1. | Parts finite. |
| `c2` | `Cov3<T>` | L² | Position covariance of object 2. | Parts finite. `c1 + c2` positive definite. |

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**Errors:**

- `InvalidInput`: a part of `r1`, `r2`, `c1` or `c2` is not finite (the name is the argument), or `c1 + c2` is not positive definite (the name is `c2`). Correct the input.
- `NoValue`: the result is above the largest value of the type. Scale the inputs.

**Example:**

```rust
use ricemath_conjunction::{Cov3, Error, mahalanobis_3d};

fn main() -> Result<(), Error> {
    let c = Cov3 {
        xx: 1.0_f64,
        xy: 0.0,
        xz: 0.0,
        yy: 1.0,
        yz: 0.0,
        zz: 1.0,
    };
    let d = mahalanobis_3d([0.0, 0.0, 0.0], [3.0, 4.0, 0.0], c, c)?;
    println!("distance = {d:.4} standard deviations");
    Ok(())
}
```

```text
distance = 3.5355 standard deviations
```

**Method:** The result is `sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2`. The code makes a [Cholesky](https://en.wikipedia.org/wiki/Cholesky_decomposition) factor of `C` and solves a triangular system, so it forms no inverse. For `r = (3, 4, 0)` and two unit covariances, the result is `5 / sqrt(2)`. The distance in the encounter plane ([mahalanobis_2d](#mahalanobis_2d)) is never larger than this one.

### `mahalanobis_3d_combined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:**

```rust
pub fn mahalanobis_3d_combined<T: Float>(r: [T; 3], c: Cov3<T>) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[T; 3]` | L | Relative position. | Finite. |
| `c` | `Cov3<T>` | L² | Combined covariance. | Parts finite. Positive definite. |

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**Errors:**

- `InvalidInput`: a part of `r` or `c` is not finite, or `c` is not positive definite (the name is `c`).
- `NoValue`: the result is above the largest value of the type.

**Example:**

```rust
use ricemath_conjunction::{Cov3, Error, mahalanobis_3d_combined};

fn main() -> Result<(), Error> {
    let c = Cov3 {
        xx: 4.0_f64,
        xy: 0.0,
        xz: 0.0,
        yy: 1.0,
        yz: 0.0,
        zz: 1.0,
    };
    let d = mahalanobis_3d_combined([2.0, 0.0, 0.0], c)?;
    println!("distance = {d:.4} standard deviations");
    Ok(())
}
```

```text
distance = 1.0000 standard deviations
```

**Method:** It is `mahalanobis_3d` for one combined covariance `C`: `d = sqrt(r^T C^-1 r)`.

### `mahalanobis_3d_batch`

**In plain words:** Computes the three-dimensional distance in standard deviations for many pairs in one call. Use it to screen a catalogue.

**Call:**

```rust
pub fn mahalanobis_3d_batch<T: Float>(
    r1: &[[T; 3]],
    r2: &[[T; 3]],
    c1: &[Cov3<T>],
    c2: &[Cov3<T>],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1, r2` | `&[[T; 3]]` | L | Positions, one per lane. | Finite. |
| `c1, c2` | `&[Cov3<T>]` | L² | Covariances, one per lane. | Parts finite. Each sum positive definite. |
| `out` | `&mut [Result<T, Error>]` | none | One result per lane. | Same length as `r1`. |

**Result:** `Ok(())` after it wrote every lane of `out`. A lane that is invalid holds its own `Err`.

**Errors:**

- `BatchError`: a slice has a length different from `r1`; no lane is written. The error names the first such argument.

**Example:**

```rust
use ricemath_conjunction::{Cov3, mahalanobis_3d_batch};

fn main() {
    let c = Cov3 {
        xx: 1.0_f64,
        xy: 0.0,
        xz: 0.0,
        yy: 1.0,
        yz: 0.0,
        zz: 1.0,
    };
    let mut out = [Ok(0.0)];
    mahalanobis_3d_batch(&[[0.0; 3]], &[[3.0, 4.0, 0.0]], &[c], &[c], &mut out).unwrap();
    println!("distance = {:.4}", out[0].unwrap());
}
```

```text
distance = 3.5355
```

**Method:** Lane `i` has the result of `mahalanobis_3d` for `r1[i]`, `r2[i]`, `c1[i]`, `c2[i]`. Every slice must have the length of `r1`. You give the output memory, so the call allocates nothing.

### `mahalanobis_3d_tail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:**

```rust
pub fn mahalanobis_3d_tail<T: Float>(d: T) -> Result<T, Error>
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `T` | none | Distance in standard deviations. | Finite and at least 0. |

**Result:** A number of type `T` from 0 to 1: the chance of a length of at least `d`.

**Errors:**

- `InvalidInput`: `d` is not finite or is less than 0 (the name is `d`).

**Example:**

```rust
use ricemath_conjunction::{Error, mahalanobis_3d_tail};

fn main() -> Result<(), Error> {
    let p = mahalanobis_3d_tail(2.0_f64)?;
    println!("tail = {p:.6}");
    Ok(())
}
```

```text
tail = 0.261464
```

**Method:** The result is `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`, the upper tail of the chi distribution with three degrees of freedom. It is 1 for `d = 0` and about 0.2615 for `d = 2`. It does not use a hard-body radius or a speed, so it is not a collision probability: for one, call [pc_foster](#pc_foster).

**When not to use this:** do not use these numbers to decide whether to move a satellite. A distance in standard deviations and its tail are screening numbers, not a collision probability. For that decision, use the collision probability ([pc_foster](#pc_foster)) and the rules of the operator.

## Errors

Each function returns `Result<value, Error>`. `Error` is a non-exhaustive enum. It implements `Display` and `core::error::Error`.
The crate checks the arguments in order, and the fields of a struct in order.
`InvalidInput { name, reason }` names the first input that is not valid.
For the exact checks, read the rustdoc of the function and the [specifications](https://github.com/ricemath/ricemath-conjunction/blob/main/spec/).

- `InvalidInput { name, reason }`: an input is wrong. Correct the input that `name` gives.
- `NoValue { reason }`: the inputs are valid, but the answer is not a finite number. This occurs for equal velocities in `closest_approach`, `encounter_frame` or `encounter_plane`, for a zero miss in `pc_max_small_radius`, and for a result outside the finite range of the floating-point type.
- `NoConvergence { reason }`: `pc_foster` or `pc_chan` reached its iteration limit.

The small-radius Pc and its maximum are approximations. Outside the small-radius case they can be more than one.

## Number types

All functions are generic over the sealed `Float` trait. It has two types: `f32` and `f64`.
Choose the type with an input suffix such as `3.0_f32`, or with a type annotation.
Use one type for all inputs of a call.

```rust
use ricemath_conjunction::{Error, normal_interval};

fn main() -> Result<(), Error> {
    let p = normal_interval(-1.0_f32, 1.0)?;
    println!("P(-1 <= Z <= 1) = {p:.6}");
    Ok(())
}
```

```text
P(-1 <= Z <= 1) = 0.682689
```

## SIMD batch kernels

The batch functions can use SIMD code. Turn it on with the cargo feature `simd`:

```text
cargo build --features simd
```

The feature is off by default. Without it, the crate has no `unsafe` code. With it, the batch functions use
AVX2 on x86-64 (with `std`) or NEON on ARM64 when supported by the processor. They check the processor at run time.
`batch_kernel()` returns `avx2` or `neon` when that kernel is available and selected, and `scalar` otherwise.

Results do not change. Each lane has the same bits as the scalar function. The gain depends on the function
and on the number of elements. See `docs/benchmarks.md` for measured times and the command to repeat them.

## Accuracy

The crate was compared with reference values for all 14 functions. The report is [docs/validation-report.json](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json).

- The reference values come from the mpmath library at 60 digits. A second, independent calculation checks them.
- Where it is possible, numpy and scipy give a cross-check in `f64`.
- Other tests check properties: symmetry, scaling and an orthonormal frame.
- The report has 757 rows for `f64` and 743 rows for `f32`.
- The error of each row is the absolute error divided by `EPSILON * scale`. The `scale` includes the conditioning of the input. This is not a relative error and not a count of ULP (the spacing between two neighbouring floating-point numbers).
- The largest error is 0.7193 for `f64` (`normal_interval`) and 0.8101 for `f32` (`normal_centred`). Every row stays inside its own bound.

The tests check these cases. They do not give a bound for every input.
They do not compare the results with another conjunction tool.

## Sources

- The formulas come from linear relative motion and the bivariate normal distribution (the bell curve in two dimensions).
- The methods carry the names of their authors: Foster numerical integration, the Chan series, and the small-radius maximum after Alfano. Vallado names the encounter frames.
- The authors wrote the code new from the mathematics. They did not read these sources, and they did not port the code of another tool.
- mpmath, numpy and scipy gave reference values for the tests only. Nobody read their source code.

[PROVENANCE.md](https://github.com/ricemath/ricemath-conjunction/blob/main/PROVENANCE.md) gives the details: each source, its version, its licence and what was read.

## Release notes

The newest release is first. [CHANGELOG.md](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md) has the full list.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New module `batch` with `apsis_gap_batch`, `encounter_duration_batch` and `batch_kernel`. A batch function computes its function for many inputs in one call. Each result has the same bits as the function for one input, or its error.
- If a slice has the wrong length, a batch function gives `BatchError` and writes no output.
- New feature `simd`, off by default. With it, the batch functions use AVX2 code on x86_64 or NEON code on ARM64. The results stay the same. Without it, the crate has no unsafe code. With it, unsafe code is in `src/simd/` only.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

- Crate `ricemath-conjunction` on crates.io, version 0.1.1.

### 0.1.0 (2026-12-07)

First release of the Rust crate on crates.io.

- Conjunction geometry: `closest_approach`, `encounter_frame` and `encounter_plane`.
- Covariance and small-radius probability: `principal_2d`, `mahalanobis_2d` and `pc_small_radius`.
- Stable standard normal masses: `normal_interval` and `normal_centred`.
- Collision probability: `pc_foster`, `pc_chan`, `pc_equal_area_square` and `pc_max_small_radius`.
- Screening filters: `apsis_gap` and `encounter_duration`.
- Each function accepts `f32` and `f64`. The errors are `InvalidInput`, `NoValue` and `NoConvergence`.
- The crate supports `no_std`, needs no allocation and has no unsafe code in the default build. `libm` is the only dependency.
- The results agree with independent reference values. The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json) lists the largest errors.

## Numbers with uncertainty

Give each input as `Measured::new(value, std_dev)`, in the same order, and call the `_u` form. The `Measured` type is shared by the ricemath libraries: a value made for one library goes into a `_u` function of this library with no conversion. The value is the same as the plain call.

```rust
use ricemath_conjunction::{normal, Measured};
let plain = normal::normal_upper_tail(2.0_f64).unwrap();
let measured = normal::normal_upper_tail_u(Measured::new(2.0, 0.01).unwrap()).unwrap();
assert_eq!(plain.to_bits(), measured.value.to_bits());
```

See [numbers with an uncertainty](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, correlated inputs and limits.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).

The [bibliography](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/bibliography/README.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
