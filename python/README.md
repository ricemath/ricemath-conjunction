# pyrmathconjunction

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

`pyrmathconjunction` is a Python package for spacecraft conjunctions. A conjunction is a close pass of two objects in space.
Two objects fly in space. Will they hit each other? This package helps you answer that question.
You give it the position, the speed and the size of the uncertainty of each object.
The package tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The package can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.
The package does not calculate orbits. You supply the states and the covariances.
You do not need to know Rust.

## Install

```sh
pip install pyrmathconjunction
```

- Python: version 3.11 or later (CPython).
- Platforms: Linux (x86_64 and aarch64), macOS (x86_64 and arm64) and Windows (AMD64).
- The package needs no other Python package.
- Import line: `import pyrmathconjunction as rc`

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 or later) | abi3 wheel | On PyPI |
| Any other platform that has Rust (for example FreeBSD, riscv64 or ppc64le) | Build from source | Use the source build steps below |
| Free-threaded Python (3.14t) | Build from source | Use the source build steps below |

For more, read the [install guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-notes.md).
To build from source, read the [install instructions](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python.md#install).

## Quick start

This program uses kilometres and seconds. The covariances are in square kilometres.
The hard-body radius (the radius of a sphere that holds both objects) is 0.3 km.
It prints the time and the distance of the closest approach, and the probability of a collision (Pc).

```python
import pyrmathconjunction as rc

first = rc.State((7000, 0, 0), (0, 7.5, 0))
second = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
covariance = rc.Cov3(1, 0, 0, 1, 0, 1)

approach = rc.closest_approach(first, second)
plane = rc.encounter_plane(first, second, covariance, covariance)

print(f"time of closest approach: {approach.t:.6g} s")
print(f"miss distance: {approach.miss:.6g} km")
print(f"collision probability: {rc.pc_foster(plane, 0.3):.6g}")
```

Output:

```text
time of closest approach: 0.0338136 s
miss distance: 0.214616 km
collision probability: 0.0219969
```


This program shows an error. Both objects have the same velocity, so they never come closer or move apart.
The call raises an exception, and the program prints what the exception tells.

```python
import pyrmathconjunction as rc

first = rc.State((7000, 0, 0), (0, 7.5, 0))
second = rc.State((7000.1, 0.5, -0.2), (0, 7.5, 0))

try:
    rc.closest_approach(first, second)
except rc.ConjunctionError as error:
    print(type(error).__name__)
    print(error.kind_name)
    print(error.name)
    print(error.reason)
```

Output:

```text
NoValueError
no_value

the relative velocity is zero
```


## Numbers with an uncertainty

You can call the same function by the same name with numbers that carry an uncertainty. The plain call
above does not change: plain numbers give the same type and the same bits as before, and no other package
is loaded. Only when an argument is not a plain number does the call take the uncertainty path.

An uncertain number is any object that has the attributes `nominal` and `std_dev`, and that supports `+`,
`-` and `*` with floats. Give the arguments in the same order as in the plain call.

```python
import pyrmathconjunction as rc


class Measured:
    """A number with a nominal value and one source of uncertainty."""

    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __add__(self, other):
        return Measured(self.nominal + float(other), self.std_dev)

    __radd__ = __add__

    def __sub__(self, other):
        return Measured(self.nominal - float(other), self.std_dev)

    def __rsub__(self, other):
        return Measured(float(other) - self.nominal, self.std_dev)

    def __mul__(self, factor):
        return Measured(self.nominal * factor, self.std_dev * abs(factor))

    __rmul__ = __mul__


plain = rc.normal_quantile(0.3)  # plain call
measured = rc.normal_quantile(Measured(0.3, 0.01))  # same name, same argument order

print(f"plain: {plain:.6g}")
print(f"same bits: {measured.nominal == plain}")
print(f"std_dev: {measured.std_dev:.4g}")
```

Output:

```text
plain: -0.524401
same bits: True
std_dev: 0.02876
```

`Measured` here is a small type for the example; use the uncertainty type of your own package. The nominal value of the result is equal to the plain
result bit for bit. If two arguments come from one source, the result keeps that link, so the difference of
two results has the standard deviation of the combined derivative. When the C function gives an error at the
nominal point, the call raises the error class of the binding with the name of the input or output. Near a
corner or the limit of an input, you get the result with a `NearLimitWarning`.
See the [guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the plain and the uncertain call side by side.

## Functions

Lengths use one unit L and times use one unit t. You choose the units, and you use them in all inputs.
For example, L is the kilometre and t is the second.
Velocities use L/t and covariances use L². Angles are in radians. Probabilities have no unit.
A covariance is a table of numbers that tells how uncertain a position is. A big number means a big uncertainty.
Each function has an `_f32` form with the same call. It rounds the inputs to single precision (32 bits).
This page names the form in each section.

Index:

- Caller-draw sampling: [`pc_monte_carlo`](#pc_monte_carlo)

- Geometry of the close pass: [`closest_approach`](#closest_approach), [`encounter_frame`](#encounter_frame), [`encounter_plane`](#encounter_plane)
- Frames and covariances in RTN: [`rtn_frame`](#rtn_frame), [`cov_rtn_to_inertial`](#cov_rtn_to_inertial), [`cov_inertial_to_rtn`](#cov_inertial_to_rtn), [`relative_state_rtn`](#relative_state_rtn), [`miss_vector_rtn`](#miss_vector_rtn), [`encounter_plane_rtn`](#encounter_plane_rtn)
- Uncertainty of the position: [`principal_2d`](#principal_2d), [`mahalanobis_2d`](#mahalanobis_2d)
- Probability of collision: [`pc_small_radius`](#pc_small_radius), [`pc_foster`](#pc_foster), [`pc_chan`](#pc_chan), [`pc_equal_area_square`](#pc_equal_area_square), [`pc_max_small_radius`](#pc_max_small_radius), [`pc_orientation_bounds`](#pc_orientation_bounds), [`pc_max_major_axis`](#pc_max_major_axis), [`pc_max_orientation_scale`](#pc_max_orientation_scale), [`pc_small_radius_scaled`](#pc_small_radius_scaled), [`pc_dilution_scales`](#pc_dilution_scales)
- Normal distribution: [`normal_interval`](#normal_interval), [`normal_centred`](#normal_centred), [`normal_upper_tail`](#normal_upper_tail), [`normal_upper_quantile`](#normal_upper_quantile), [`normal_quantile`](#normal_quantile)
- Screening filters: [`apsis_gap`](#apsis_gap), [`encounter_duration`](#encounter_duration), [`ellipsoid_entry_exit`](#ellipsoid_entry_exit), [`ellipsoid_duration`](#ellipsoid_duration)

## Geometry of the close pass

### `closest_approach`

- **In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.
- **Call:** `closest_approach(s1: State, s2: State) -> Approach`. The `_f32` form is `closest_approach_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `State` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `State` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** An `Approach` with `t` (time of closest approach after the common time, in t; negative if the objects already move apart), `miss` (smallest distance, in L) and `speed` (relative speed, in L/t).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s1` or `s2` is not finite. `error.name` names the state. Correct the number.
  - `NoValueError` (also `ArithmeticError`): both velocities are equal, so there is no closest time. Give two different velocities.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  a = rc.closest_approach(s1, s2)
  print(f"t = {a.t:.6g}")
  print(f"miss = {a.miss:.6g}")
  print(f"speed = {a.speed:.6g}")
  ```

  Output:

  ```text
  t = 0.0338136
  miss = 0.214616
  speed = 14.903
  ```

- **Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `encounter_frame`

- **In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.
- **Call:** `encounter_frame(s1: State, s2: State) -> Frame`. The `_f32` form is `encounter_frame_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `State` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `State` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s1` or `s2` is not finite. `error.name` names the state. Correct the number.
  - `NoValueError` (also `ArithmeticError`): both velocities are equal, or a step gives a value that is not finite. Give two different velocities.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  f = rc.encounter_frame(s1, s2)
  print("x =", ", ".join(f"{v:.6g}" for v in f.x))
  print("y =", ", ".join(f"{v:.6g}" for v in f.y))
  print("z =", ", ".join(f"{v:.6g}" for v in f.z))
  ```

  Output:

  ```text
  x = 0.465949, -0.0178114, -0.884632
  y = 0, -0.999797, 0.0201301
  z = -0.884811, -0.00937963, -0.465855
  ```

- **Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `encounter_plane`

- **In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.
- **Call:** `encounter_plane(s1: State, s2: State, c1: Cov3, c2: Cov3) -> Encounter`. The `_f32` form is `encounter_plane_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `State` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `State` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |
  | `c1` | `Cov3` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the frame of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |
  | `c2` | `Cov3` | L² | Position covariance of object 2 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the frame of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** An `Encounter` with the miss point `xm`, `zm` (in L) and the combined covariance `sxx`, `sxz`, `szz` (in L²) in the encounter plane.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s1` or `s2` is not finite. `error.name` names the state. Correct the number.
  - `InvalidInputError` (also `ValueError`): a covariance is not valid (`error.name` is `c1` or `c2`). Correct the diagonal or the minors.
  - `NoValueError` (also `ArithmeticError`): both velocities are equal, so there is no closest time. Give two different velocities.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use smaller or less extreme numbers. A covariance of zero is accepted here, but the probability functions then reject the result.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  cov = rc.Cov3(1, 0, 0, 1, 0, 1)
  p = rc.encounter_plane(s1, s2, cov, cov)
  print(f"xm = {p.xm:.6g}")
  print(f"zm = {p.zm:.6g}")
  print(f"sxx = {p.sxx:.6g}")
  print(f"sxz = {p.sxz:.6g}")
  print(f"szz = {p.szz:.6g}")
  ```

  Output:

  ```text
  xm = 0.214616
  zm = 0
  sxx = 2
  sxz = 0
  szz = 2
  ```

- **Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

## Frames and covariances in RTN

### `rtn_frame`

- **In plain words:** Gives you the three axes that follow one object: away from the centre of the Earth, along the path, and across the orbit plane. Use it when a covariance is given in these axes (RTN).
- **Call:** `rtn_frame(s: State) -> Frame`. The `_f32` form is `rtn_frame_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `State` | L, L/t | Position and velocity of one object | Six finite numbers; the position must not be zero and must not be parallel to the velocity |

- **Result:** A `Frame` with three unit vectors: `x` (radial, along the position), `y` (transverse) and `z` (normal, along the angular momentum).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s` is not finite. Correct the number.
  - `NoValueError` (also `ArithmeticError`): the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  f = rc.rtn_frame(s1)
  print("x =", ", ".join(f"{v:.6g}" for v in f.x))
  print("y =", ", ".join(f"{v:.6g}" for v in f.y))
  print("z =", ", ".join(f"{v:.6g}" for v in f.z))
  ```

  Output:

  ```text
  x = 1, 0, 0
  y = 0, 1, 0
  z = 0, 0, 1
  ```

- **Method:** It takes `x` along the position, `z` along the cross product of position and velocity, and `y` as `z` cross `x`.

### `cov_rtn_to_inertial`

- **In plain words:** Turns an uncertainty that is given in the RTN axes of an object into the same uncertainty in the fixed (inertial) axes. Use it before you combine covariances of two objects.
- **Call:** `cov_rtn_to_inertial(s: State, c: Cov3) -> Cov3`. The `_f32` form is `cov_rtn_to_inertial_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `State` | L, L/t | Position and velocity of one object | Six finite numbers; the position must not be zero and must not be parallel to the velocity |
  | `c` | `Cov3` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in RTN axes | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** A `Cov3` in the inertial frame, in L².
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s` is not finite. Correct the number.
  - `InvalidInputError` (also `ValueError`): a number in `c` is not finite, or a diagonal value is less than 0. Correct the covariance.
  - `NoValueError` (also `ArithmeticError`): the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  cov = rc.Cov3(1, 0, 0, 1, 0, 1)
  c = rc.cov_rtn_to_inertial(s1, cov)
  print(f"xx = {c.xx:.6g}")
  print(f"xy = {c.xy:.6g}")
  print(f"xz = {c.xz:.6g}")
  print(f"yy = {c.yy:.6g}")
  print(f"yz = {c.yz:.6g}")
  print(f"zz = {c.zz:.6g}")
  ```

  Output:

  ```text
  xx = 1
  xy = 0
  xz = 0
  yy = 1
  yz = 0
  zz = 1
  ```

- **Method:** It forms F^T C F, where the rows of F are the RTN axes.

### `cov_inertial_to_rtn`

- **In plain words:** Turns an uncertainty in the fixed (inertial) axes into the RTN axes of an object. Use it when you want to read the uncertainty as radial, transverse and normal parts.
- **Call:** `cov_inertial_to_rtn(s: State, c: Cov3) -> Cov3`. The `_f32` form is `cov_inertial_to_rtn_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s` | `State` | L, L/t | Position and velocity of one object | Six finite numbers; the position must not be zero and must not be parallel to the velocity |
  | `c` | `Cov3` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the inertial frame | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** A `Cov3` in RTN axes, in L².
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s` is not finite. Correct the number.
  - `InvalidInputError` (also `ValueError`): a number in `c` is not finite, or a diagonal value is less than 0. Correct the covariance.
  - `NoValueError` (also `ArithmeticError`): the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  cov = rc.Cov3(1, 0, 0, 1, 0, 1)
  c = rc.cov_inertial_to_rtn(s1, cov)
  print(f"xx = {c.xx:.6g}")
  print(f"xy = {c.xy:.6g}")
  print(f"xz = {c.xz:.6g}")
  print(f"yy = {c.yy:.6g}")
  print(f"yz = {c.yz:.6g}")
  print(f"zz = {c.zz:.6g}")
  ```

  Output:

  ```text
  xx = 1
  xy = 0
  xz = 0
  yy = 1
  yz = 0
  zz = 1
  ```

- **Method:** It forms F C F^T, where the rows of F are the RTN axes.

### `relative_state_rtn`

- **In plain words:** Gives the position and the velocity of object 2 as object 1 sees them, in the RTN axes of object 1. Use it to read the pass as radial, transverse and normal parts.
- **Call:** `relative_state_rtn(s1: State, s2: State) -> State`. The `_f32` form is `relative_state_rtn_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `State` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `State` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A `State` with the relative position `r` (in L) and the relative velocity `v` (in L/t) of object 2 seen from object 1, in the RTN axes of object 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s1` or `s2` is not finite. `error.name` names the state. Correct the number.
  - `NoValueError` (also `ArithmeticError`): the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  d = rc.relative_state_rtn(s1, s2)
  print("r =", ", ".join(f"{v:.6g}" for v in d.r))
  print("v =", ", ".join(f"{v:.6g}" for v in d.v))
  ```

  Output:

  ```text
  r = 0.1, 0.5, -0.2
  v = 0, -14.9, 0.3
  ```

- **Method:** It projects the difference of the two positions and of the two velocities on the RTN axes of `s1`. It adds no term for the turning of the axes.

### `miss_vector_rtn`

- **In plain words:** Gives the miss vector at the closest time in the RTN axes of object 1. Use it to tell on which side, and in which direction, the objects pass each other.
- **Call:** `miss_vector_rtn(s1: State, s2: State) -> Vec3`. The `_f32` form is `miss_vector_rtn_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `State` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `State` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |

- **Result:** A `Vec3` with `x` (radial), `y` (transverse) and `z` (normal) parts of the miss vector at the closest time, in L.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s1` or `s2` is not finite. `error.name` names the state. Correct the number.
  - `NoValueError` (also `ArithmeticError`): both velocities are equal, so there is no closest time. Give two different velocities.
  - `NoValueError` (also `ArithmeticError`): the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  m = rc.miss_vector_rtn(s1, s2)
  print(f"x = {m.x:.6g}")
  print(f"y = {m.y:.6g}")
  print(f"z = {m.z:.6g}")
  ```

  Output:

  ```text
  x = 0.1
  y = -0.0038226
  z = -0.189856
  ```

- **Method:** It finds the closest time, moves the relative position to that time and projects it on the RTN axes of `s1`.

### `mahalanobis_3d`

- **In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.
- **Call:** `mahalanobis_3d(r1: Vec3, r2: Vec3, c1: Cov3, c2: Cov3) -> float`. The `_f32` form is `mahalanobis_3d_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r1` | `Vec3` | L | Position of object 1 | Three finite numbers |
  | `r2` | `Vec3` | L | Position of object 2, in the same frame | Three finite numbers |
  | `c1` | `Cov3` | L^2 | Position covariance of object 1 | Six finite numbers |
  | `c2` | `Cov3` | L^2 | Position covariance of object 2 | Six finite numbers; `c1 + c2` must be positive definite |

- **Result:** A `float` without a unit: `sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a part of `r1`, `r2`, `c1` or `c2` is not finite, or `c1 + c2` is not positive definite. `error.name` is `r1`, `r2`, `c1` or `c2` (the last for the covariance sum). Correct the input.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  r1 = rc.Vec3(0, 0, 0)
  r2 = rc.Vec3(3, 4, 0)
  c = rc.Cov3(1, 0, 0, 1, 0, 1)
  print(f"d = {rc.mahalanobis_3d(r1, r2, c, c):.12g}")
  ```

  Output:

  ```text
  d = 3.53553390593
  ```

- **Method:** It makes a Cholesky factor of `C`, solves with it and takes the length. It forms no inverse.

### `mahalanobis_3d_combined`

- **In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.
- **Call:** `mahalanobis_3d_combined(r: Vec3, c: Cov3) -> float`. The `_f32` form is `mahalanobis_3d_combined_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `Vec3` | L | Miss vector | Three finite numbers |
  | `c` | `Cov3` | L^2 | Combined covariance | Six finite numbers; positive definite |

- **Result:** A `float` without a unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a part of `r` or `c` is not finite, or `c` is not positive definite. `error.name` is `r` or `c`. Correct the input.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  r = rc.Vec3(2, 0, 0)
  c = rc.Cov3(4, 0, 0, 1, 0, 1)
  print(f"d = {rc.mahalanobis_3d_combined(r, c):.12g}")
  ```

  Output:

  ```text
  d = 1
  ```

- **Method:** It is `mahalanobis_3d` for one combined covariance.

### `mahalanobis_3d_tail`

- **In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.
- **Call:** `mahalanobis_3d_tail(d: float) -> float`. The `_f32` form is `mahalanobis_3d_tail_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `d` | `float` | none | Distance in standard deviations | Finite and at least 0 |

- **Result:** A `float` from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `d` is not finite or is less than 0. `error.name` is `d`. Give a finite `d` of 0 or more.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  print(f"p = {rc.mahalanobis_3d_tail(2.0):.12g}")
  ```

  Output:

  ```text
  p = 0.261464129949
  ```

- **Method:** `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`.

### `encounter_plane_rtn`

- **In plain words:** Does the same as `encounter_plane`, but the two covariances are given in the RTN axes of their objects. Use it when your data provider gives RTN covariances.
- **Call:** `encounter_plane_rtn(s1: State, s2: State, c1_rtn: Cov3, c2_rtn: Cov3) -> Encounter`. The `_f32` form is `encounter_plane_rtn_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `s1` | `State` | L, L/t | Position `r` and velocity `v` of object 1 | Six finite numbers |
  | `s2` | `State` | L, L/t | Position and velocity of object 2, at the same time and in the same frame as `s1` | Six finite numbers; the velocity must differ from the velocity of `s1` |
  | `c1_rtn` | `Cov3` | L² | Position covariance of object 1 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the RTN axes of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |
  | `c2_rtn` | `Cov3` | L² | Position covariance of object 2 (`xx`, `xy`, `xz`, `yy`, `yz`, `zz`), in the RTN axes of its state | Finite; diagonal at least 0; each 2 x 2 principal minor at least 0 |

- **Result:** An `Encounter` with the miss point `xm`, `zm` (in L) and the combined covariance `sxx`, `sxz`, `szz` (in L²) in the encounter plane.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number in `s1` or `s2` is not finite. `error.name` names the state. Correct the number.
  - `InvalidInputError` (also `ValueError`): a covariance is not valid (`error.name` is `c1_rtn` or `c2_rtn`). Correct the diagonal or the minors.
  - `NoValueError` (also `ArithmeticError`): both velocities are equal, so there is no closest time. Give two different velocities.
  - `NoValueError` (also `ArithmeticError`): the position is zero, or parallel to the velocity, so there are no RTN axes. Give a valid state.
  - `NoValueError` (also `ArithmeticError`): a result is not finite. Use smaller or less extreme numbers.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
  s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
  cov = rc.Cov3(1, 0, 0, 1, 0, 1)
  p = rc.encounter_plane_rtn(s1, s2, cov, cov)
  print(f"xm = {p.xm:.6g}")
  print(f"zm = {p.zm:.6g}")
  print(f"sxx = {p.sxx:.6g}")
  print(f"sxz = {p.sxz:.6g}")
  print(f"szz = {p.szz:.6g}")
  ```

  Output:

  ```text
  xm = 0.214616
  zm = 0
  sxx = 2
  sxz = 0
  szz = 2
  ```

- **Method:** It turns each covariance into inertial axes, and then does the same steps as `encounter_plane`.

## Uncertainty of the position

### `principal_2d`

- **In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.
- **Call:** `principal_2d(sxx: float, sxy: float, syy: float) -> Principal2`. The `_f32` form is `principal_2d_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sxx` | `float` | L² | Variance along the first axis | Finite and at least 0 |
  | `sxy` | `float` | L² | Covariance of the two axes | Finite; `sxy²` at most `sxx * syy` |
  | `syy` | `float` | L² | Variance along the second axis | Finite and at least 0 |

- **Result:** A `Principal2` with `var_major` (the larger eigenvalue, in L²), `var_minor` (the smaller, at least 0, in L²) and `angle` (direction of the long axis, in radians, above -π/2 and up to π/2).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy²` is more than `sxx * syy`. `error.name` names the input.
  - `NoValueError` (also `ArithmeticError`): a result is too large for the number type. Use smaller numbers.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  p = rc.principal_2d(0.04, 0.01, 0.09)
  print(f"var_major = {p.var_major:.6g}")
  print(f"var_minor = {p.var_minor:.6g}")
  print(f"angle = {p.angle:.6g}")
  ```

  Output:

  ```text
  var_major = 0.0919258
  var_minor = 0.0380742
  angle = 1.38054
  ```

- **Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `mahalanobis_2d`

- **In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.
- **Call:** `mahalanobis_2d(e: Encounter) -> float`. The `_f32` form is `mahalanobis_2d_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |

- **Result:** A `float` without unit: the distance in standard deviations.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant). Correct the input.
  - `NoValueError` (also `ArithmeticError`): the result is not finite. Use smaller numbers.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  x = rc.mahalanobis_2d(e)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  1.05409
  ```

- **Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

## Probability of collision

### `pc_small_radius`

- **In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.
- **Call:** `pc_small_radius(e: Encounter, r: float) -> float`. The `_f32` form is `pc_small_radius_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `float` without unit: the probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the smaller standard deviation is zero or a value is not finite. Use a valid covariance.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  x = rc.pc_small_radius(e, r)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.0119532
  ```

- **Method:** It multiplies the area of the disk by the Gaussian density at the miss point. Use it only when the radius is small, compared with the uncertainty.

### `pc_monte_carlo`

- **In plain words:** Counts hits from the position and velocity draws you supply.
- **Call:** `pc_monte_carlo(relative: State, covariance: tuple, r: float, normals: tuple, alpha: float) -> MonteCarlo`. The single precision form is `pc_monte_carlo_f32(...)`.
- **Inputs:** The relative state is in L and L/t. The covariance has exactly 36
  row-major entries ordered `(rx, ry, rz, vx, vy, vz)` with blocks in L²,
  L²/t and L²/t². It is finite, symmetric and positive semidefinite. The
  radius `r` is positive, in L. The finite, dimensionless standard normal
  draws are a nonempty flat sequence with six values per sample. The failure
  probability `alpha` is dimensionless and strictly between zero and one.
- **Result:** A frozen `MonteCarlo` with integer `hits` and `samples`,
  dimensionless probability `pc`, and dimensionless confidence bounds `lo`
  and `hi`. Coverage requires independent normal draws. Deterministic draws
  reproduce counts but give no coverage guarantee.
- **Errors:** `InvalidInputError` names `relative`, `covariance`, `r`,
  `normals` or `alpha`. `NoValueError` reports arithmetic that cannot be
  represented finitely. Wrong covariance length raises `ValueError`.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  relative = rc.State((0, 0, 0), (0, 1, 0))
  covariance = (0.0,) * 36
  # These deterministic draws illustrate the call, not a random experiment.
  result = rc.pc_monte_carlo(relative, covariance, 1.0, (0.0,) * 12, 0.05)
  print(result.hits, result.samples, result.pc)
  ```

  Output:

  ```text
  2 2 1.0
  ```

- **Method:** Forms Gaussian samples from a semidefinite Cholesky factor,
  counts strict hits over all real time, and gives conservative binomial
  confidence bounds. It adds no jitter and has no random number generator.

### `pc_foster`

- **In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.
- **Call:** `pc_foster(e: Encounter, r: float) -> float`. The `_f32` form is `pc_foster_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `float` without unit: the probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the smaller standard deviation is zero or a value is not finite. Use a valid covariance.
  - `NoConvergenceError` (also `ArithmeticError`): the integration does not converge within 10 refinements. Use a different radius or covariance.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  x = rc.pc_foster(e, r)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.0119159
  ```

- **Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `pc_chan`

- **In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.
- **Call:** `pc_chan(e: Encounter, r: float) -> float`. The `_f32` form is `pc_chan_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `float` without unit: the probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): a value is not finite. Use smaller numbers.
  - `NoConvergenceError` (also `ArithmeticError`): the series needs more than 100000 terms, or the mixture needs more than 2^20 terms. Use a different radius or covariance.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  x = rc.pc_chan(e, r)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.0118979
  ```

- **Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `pc_equal_area_square`

- **In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.
- **Call:** `pc_equal_area_square(e: Encounter, r: float) -> float`. The `_f32` form is `pc_equal_area_square_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `float` without unit: the probability, from 0 to 1.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the smaller standard deviation is zero or a value is not finite. Use a valid covariance.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  x = rc.pc_equal_area_square(e, r)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.0119142
  ```

- **Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `pc_max_small_radius`

- **In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.
- **Call:** `pc_max_small_radius(e: Encounter, r: float) -> PcMax`. The `_f32` form is `pc_max_small_radius_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `PcMax` with `pc` (the largest probability, without unit) and `k` (the scale of the covariance that gives it, without unit).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the miss is zero, or the result is not finite. Give a miss that is not zero.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  m = rc.pc_max_small_radius(e, r)
  print(f"pc = {m.pc:.6g}")
  print(f"k = {m.k:.6g}")
  ```

  Output:

  ```text
  pc = 0.0137955
  k = 0.745356
  ```

- **Method:** It scales the covariance by `k²` and finds the `k` that gives the largest small-radius probability.

### `pc_orientation_bounds`

- **In plain words:** Gives the lowest and the highest probability that you get when the covariance turns around the miss point and keeps its shape. Use it to see how much the unknown direction of the uncertainty matters. Like the small-radius probability, it is an approximation.
- **Call:** `pc_orientation_bounds(e: Encounter, r: float) -> Pair`. The `_f32` form is `pc_orientation_bounds_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `Pair` with `lo` (the smallest small-radius probability) and `hi` (the largest), over all turns of the covariance. Both have no unit.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): a smaller standard deviation is zero. Use a valid covariance.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  b = rc.pc_orientation_bounds(e, r)
  print(f"lo = {b.lo:.6g}")
  print(f"hi = {b.hi:.6g}")
  ```

  Output:

  ```text
  lo = 0.0111513
  hi = 0.0157805
  ```

- **Method:** It takes the two eigenvalues of the covariance and evaluates the small-radius formula at the two extreme turns.

### `pc_max_major_axis`

- **In plain words:** Gives the largest probability that you get when you stretch or shrink only the longest axis of the uncertainty, and the scale at which it happens. Use it when only that axis is poorly known. It is an approximation.
- **Call:** `pc_max_major_axis(e: Encounter, r: float) -> PcMax`. The `_f32` form is `pc_max_major_axis_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `PcMax` with `pc` (the largest small-radius probability, without unit) and `k` (the scale of the major axis that gives it, without unit).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the miss is zero, or a smaller standard deviation is zero. Give a miss that is not zero.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  m = rc.pc_max_major_axis(e, r)
  print(f"pc = {m.pc:.6g}")
  print(f"k = {m.k:.6g}")
  ```

  Output:

  ```text
  pc = 0.016953
  k = 0.745356
  ```

- **Method:** It scales only the major axis of the covariance and finds the scale that gives the largest small-radius probability.

### `pc_max_orientation_scale`

- **In plain words:** Gives the largest probability that you get when the covariance can turn and change its size. Use it for a worst-case screening. It is an approximation, and it can be more than one when the radius is not small.
- **Call:** `pc_max_orientation_scale(e: Encounter, r: float) -> PcMax`. The `_f32` form is `pc_max_orientation_scale_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |

- **Result:** A `PcMax` with `pc` (the largest small-radius probability, without unit) and `k` (the scale that gives it, without unit).
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the miss is zero, or a smaller standard deviation is zero. Give a miss that is not zero.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  m = rc.pc_max_orientation_scale(e, r)
  print(f"pc = {m.pc:.6g}")
  print(f"k = {m.k:.6g}")
  ```

  Output:

  ```text
  pc = 0.027591
  k = 0.527046
  ```

- **Method:** It uses the closed form of the maximum over all turns and all scales of the covariance.

### `pc_small_radius_scaled`

- **In plain words:** Gives the small-radius probability when you make the covariance bigger or smaller by a scale `k`. Use it to see how the probability changes when the uncertainty is wrong by a known factor.
- **Call:** `pc_small_radius_scaled(e: Encounter, r: float, k: float) -> float`. The `_f32` form is `pc_small_radius_scaled_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |
  | `k` | `float` | none | Scale of the covariance: the covariance is multiplied by `k²` | Finite and greater than 0 |

- **Result:** A `float` without unit: the small-radius probability for the scaled covariance.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` or `k` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the result is not finite. Use smaller numbers.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  x = rc.pc_small_radius_scaled(e, r, 2.0)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.00453294
  ```

- **Method:** It evaluates the small-radius formula with the covariance multiplied by `k²`.

### `pc_dilution_scales`

- **In plain words:** Finds the two scales of the covariance at which the probability falls to a level that you choose. Use it to see how wrong the uncertainty must be before the risk is below that level (the dilution region).
- **Call:** `pc_dilution_scales(e: Encounter, r: float, threshold: float) -> Pair`. The `_f32` form is `pc_dilution_scales_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | `Encounter` | L, L² | Miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane | All finite; `sxx` > 0, `szz` > 0, `sxx * szz - sxz²` > 0 |
  | `r` | `float` | L | Hard-body radius | Finite and greater than 0 |
  | `threshold` | `float` | none | Probability level to cross | Finite and greater than 0 |

- **Result:** A `Pair` with `lo` and `hi`: the two scales `k` (without unit) at which the small-radius probability equals the threshold. Between them the probability is above the threshold.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a field of `e` is not valid (`error.name` is the field, or `sxz` for the determinant), or `r` or `threshold` is not finite or not greater than 0. Correct the input.
  - `NoValueError` (also `ArithmeticError`): the miss is zero, the threshold is more than the largest probability, or the result is not finite. Use a lower threshold.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  e = rc.Encounter(0.2, 0.1, 0.04, 0.0, 0.09)
  r = 0.05
  s = rc.pc_dilution_scales(e, r, 1e-4)
  print(f"lo = {s.lo:.6g}")
  print(f"hi = {s.hi:.6g}")
  ```

  Output:

  ```text
  lo = 0.263403
  hi = 14.4145
  ```

- **Method:** It solves the equation of the small-radius probability with the Lambert W function, on its two branches.

## Normal distribution

### `normal_interval`

- **In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.
- **Call:** `normal_interval(lo: float, hi: float) -> float`. The `_f32` form is `normal_interval_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lo` | `float` | none | Lower bound, in standard deviations | Not NaN |
  | `hi` | `float` | none | Upper bound, in standard deviations | Not NaN; at least `lo` |

- **Result:** A `float` without unit: the probability that a standard normal value lies between `lo` and `hi`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `lo` or `hi` is NaN, or `hi` is less than `lo`. `error.name` names the input.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.normal_interval(-1.0, 2.0)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.818595
  ```

- **Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `normal_centred`

- **In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.
- **Call:** `normal_centred(centre: float, half: float) -> float`. The `_f32` form is `normal_centred_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `centre` | `float` | none | Centre of the interval, in standard deviations | Finite |
  | `half` | `float` | none | Half width of the interval | Finite and at least 0 |

- **Result:** A `float` without unit: the probability that a standard normal value lies within `half` of `centre`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `centre` is not finite, or `half` is not finite or is less than 0. `error.name` names the input.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.normal_centred(0.5, 1.5)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.818595
  ```

- **Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `normal_upper_tail`

- **In plain words:** Gives the chance that a normal value is above a point. For example, 3 standard deviations gives about 1 in 750. Use it for a one-sided test.
- **Call:** `normal_upper_tail(x: float) -> float`. The `_f32` form is `normal_upper_tail_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x` | `float` | none | Point, in standard deviations | Not NaN |

- **Result:** A `float` without unit: the probability that a standard normal value is more than `x`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `x` is NaN. Give a number.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.normal_upper_tail(3.0)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.0013499
  ```

- **Method:** It uses the complementary error function, so the far tail keeps its digits.

### `normal_upper_quantile`

- **In plain words:** Does the reverse of `normal_upper_tail`: it gives the point above which a chosen share of the normal values lie. Use it to find the number of standard deviations for a given risk.
- **Call:** `normal_upper_quantile(q: float) -> float`. The `_f32` form is `normal_upper_quantile_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | `float` | none | Upper-tail probability | Greater than 0 and less than 1 |

- **Result:** A `float` in standard deviations: the point `x` where the upper tail equals `q`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `q` is not between 0 and 1. Give a number inside the range.
  - `NoValueError` (also `ArithmeticError`): the iteration does not converge. Use a value that is not so near 0 or 1.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.normal_upper_quantile(0.001)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  3.09023
  ```

- **Method:** It starts from the leading term of the tail and applies at most eight Halley steps.

### `normal_quantile`

- **In plain words:** Gives the point below which a chosen share of the normal values lie. For example, 0.975 gives about 1.96. Use it to find limits of a confidence interval.
- **Call:** `normal_quantile(p: float) -> float`. The `_f32` form is `normal_quantile_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `float` | none | Lower-tail probability | Greater than 0 and less than 1 |

- **Result:** A `float` in standard deviations: the point `x` where the probability of a smaller value equals `p`.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `p` is not between 0 and 1. Give a number inside the range.
  - `NoValueError` (also `ArithmeticError`): the iteration does not converge. Use a value that is not so near 0 or 1.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.normal_quantile(0.975)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  1.95996
  ```

- **Method:** It uses the inverse of the upper tail, with the sign reversed.

## Screening filters

### `apsis_gap`

- **In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.
- **Call:** `apsis_gap(a1: float, e1: float, a2: float, e2: float) -> float`. The `_f32` form is `apsis_gap_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a1` | `float` | L | Semi-major axis of orbit 1 | Finite and greater than 0 |
  | `e1` | `float` | none | Eccentricity of orbit 1 | Finite; at least 0 and less than 1 |
  | `a2` | `float` | L | Semi-major axis of orbit 2 | Finite and greater than 0 |
  | `e2` | `float` | none | Eccentricity of orbit 2 | Finite; at least 0 and less than 1 |

- **Result:** A `float` in L: the gap between the two orbits in distance from the centre. A negative value means that the distance ranges overlap.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more. `error.name` names the input.
  - `NoValueError` (also `ArithmeticError`): the gap is not finite. Use smaller numbers.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.apsis_gap(7000.0, 0.001, 7200.0, 0.002)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  178.6
  ```

- **Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `encounter_duration`

- **In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.
- **Call:** `encounter_duration(miss: float, speed: float, d: float) -> float`. The `_f32` form is `encounter_duration_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `miss` | `float` | L | Miss distance | Finite and at least 0 |
  | `speed` | `float` | L/t | Relative speed | Finite and greater than 0 |
  | `d` | `float` | L | Radius of the sphere | Finite and greater than 0 |

- **Result:** A `float` in t: the time that the path spends inside the sphere.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0. `error.name` names the input.
  - `NoValueError` (also `ArithmeticError`): the result is not finite. Use smaller numbers.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  x = rc.encounter_duration(0.2, 7.5, 1.0)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  0.261279
  ```

- **Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `ellipsoid_entry_exit`

- **In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the safety volume around an object is not a sphere.
- **Call:** `ellipsoid_entry_exit(dr: Vec3, dv: Vec3, axes: Vec3) -> Pair`. The `_f32` form is `ellipsoid_entry_exit_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dr` | `Vec3` | L | Relative position at time 0 | Finite |
  | `dv` | `Vec3` | L/t | Relative velocity | Finite |
  | `axes` | `Vec3` | L | Semi-axes `x`, `y`, `z` of the ellipsoid, which is centred on object 1 | Finite; greater than 0 |

- **Result:** A `Pair` with `lo` (the entry time) and `hi` (the exit time), in t. A time can be negative.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number is not finite, or an axis is not greater than 0. `error.name` names the input.
  - `NoValueError` (also `ArithmeticError`): the relative velocity is zero, or the path misses the ellipsoid. Check the path.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  dr = rc.Vec3(-1.0, -0.5, 0.2)
  dv = rc.Vec3(0.5, 0.2, 0.0)
  axes = rc.Vec3(1.0, 0.6, 0.4)
  t = rc.ellipsoid_entry_exit(dr, dv, axes)
  print(f"lo = {t.lo:.6g}")
  print(f"hi = {t.hi:.6g}")
  ```

  Output:

  ```text
  lo = 0.731289
  hi = 3.5764
  ```

- **Method:** It solves the quadratic equation of a straight path in an ellipsoid with stable roots.

### `ellipsoid_duration`

- **In plain words:** Gives how long a straight path stays inside an ellipsoid. It is 0 when the path misses the ellipsoid.
- **Call:** `ellipsoid_duration(dr: Vec3, dv: Vec3, axes: Vec3) -> float`. The `_f32` form is `ellipsoid_duration_f32(...)` with the same arguments and result type. It rounds the inputs to single precision.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dr` | `Vec3` | L | Relative position at time 0 | Finite |
  | `dv` | `Vec3` | L/t | Relative velocity | Finite |
  | `axes` | `Vec3` | L | Semi-axes `x`, `y`, `z` of the ellipsoid, which is centred on object 1 | Finite; greater than 0 |

- **Result:** A `float` in t: the time that the path spends inside the ellipsoid.
- **Errors:**
  - `InvalidInputError` (also `ValueError`): a number is not finite, or an axis is not greater than 0. `error.name` names the input.
  - `NoValueError` (also `ArithmeticError`): the relative velocity is zero. Give a moving path.
- **Example:**

  ```python
  import pyrmathconjunction as rc

  dr = rc.Vec3(-1.0, -0.5, 0.2)
  dv = rc.Vec3(0.5, 0.2, 0.0)
  axes = rc.Vec3(1.0, 0.6, 0.4)
  x = rc.ellipsoid_duration(dr, dv, axes)
  print(f"{x:.6g}")
  ```

  Output:

  ```text
  2.84511
  ```

- **Method:** It uses the discriminant of the same quadratic equation: duration = 2 √disc / A.

## Errors

A failed call raises a subclass of `ConjunctionError`. Catch `ConjunctionError` to catch all of them.
An exception has these attributes:

- `kind_name`: the name of the kind of error, for example `INVALID_INPUT`.
- `name`: the name of the input that is wrong.
- `reason`: a short text that tells why.
- `status` and `kind`: the numbers of the status and of the kind.


```python
import pyrmathconjunction as rc

try:
    rc.normal_interval(2.0, 1.0)
except rc.InvalidInputError as error:
    print(isinstance(error, ValueError))
    print(error.kind_name)
    print(error.name)
    print(error.reason)
```

Output:

```text
True
invalid_input
hi
must be at least lo
```


The classes:

- `InvalidInputError` (also `ValueError`): an input is not valid. The field `name` identifies the input.
- `NoValueError` (also `ArithmeticError`): the inputs are valid, but there is no finite result.
- `NoConvergenceError` (also `ArithmeticError`): a calculation reached its iteration limit.
- `NullPointerError` (also `ValueError`), `PanicError` and `UnknownError` (also `RuntimeError`): faults in the native layer. You should not see them.
- `LibraryNotFoundError` (also `OSError`): the compiled library is missing. It is not a subclass of `ConjunctionError`. Read the [Python guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python.md) to find the cause.

A wrong argument can also raise a Python error such as `TypeError`.

## Number types

You can pass `int` or `float` values.
You can pass the package dataclasses or sequences with the same layout.
The `_f32` functions round the inputs to single precision.
All results are Python floats or frozen dataclasses (a frozen dataclass is a small record that you cannot change).

- `State(r, v)`: position and velocity, each a tuple of three numbers.
- `Cov3(xx, xy, xz, yy, yz, zz)`: the six different numbers of a symmetric 3 x 3 covariance.
- `Encounter(xm, zm, sxx, sxz, szz)`: the miss point and the covariance in the encounter plane.
- `Vec3(x, y, z)`, `Pair(lo, hi)`, `PcMax(pc, k)`, `Approach(t, miss, speed)`, `Frame(x, y, z)` and `Principal2(var_major, var_minor, angle)`: results.

The small-radius probability and its maxima are approximations.
Outside the small-radius regime they can be more than one.


Use the same function name for Python floats, integers, and `fractions.Fraction` values.
All floats keep the usual double precision result. With only integers and fractions,
the binding calls the C ratio form. The current ratio forms return rounded floats or
result records, so a Fraction input does not promise an exact answer. An exact result,
when an indexed form supplies one, is represented by `fractions.Fraction`.

```python
from fractions import Fraction
import pyrmathconjunction as rc

print(rc.normal_upper_tail(0.0))  # 0.5 (plain float)
print(rc.normal_upper_tail(0))  # 0.5 (integer input)
print(rc.normal_upper_tail(Fraction(0)))  # 0.5 (ratio input)
```

Output:

```text
0.5
0.5
0.5
```

A float mixed with integers or fractions selects the plain float form. Each integer
must fit exactly in a Python float: `2**53 + 1` raises `ValueError`. This check also
applies inside input records and arrays. Booleans raise `TypeError`. C ratio inputs
must have a numerator and a positive denominator within signed 64-bit range; values
outside that range raise `OverflowError`. A zero denominator is refused by `Fraction`
before the function is called.

If every real input (including record fields and array items) is `numpy.float32`,
the name selects the single precision form. NumPy is optional and is never imported
by this package. Mixed NumPy and Python floats select the plain float form.
The existing explicit `_f32` names also remain available. A finite input above the
single precision range raises `OverflowError` on that explicit route.

```python
import numpy as np
import pyrmathconjunction as rc

print(rc.normal_upper_tail(np.float32(0)))  # 0.5 (single precision)
print(rc.normal_upper_tail_f32(0.0))  # 0.5 (explicit single precision)
```

Output:

```text
0.5
0.5
```

The current state, vector, covariance, and array bindings have no ratio adapter;
they keep their float and single precision forms. This includes the Monte Carlo
array inputs. Batch functions without a Python binding remain unavailable.
The [number form coverage page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python-number-forms.md) names every exception
and explains the missing adapter or workspace. The inventory contains no exact
Fraction result for the current Python functions.


## Accuracy

The [validation report](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/validation-report.json) compares 14 functions of the library with reference values.
It has 757 `f64` rows and 743 `f32` rows.
The reference values come from mpmath at 60 digits, with numpy and scipy cross-checks where recorded.
The error of a row is the absolute error divided by `EPSILON * scale`, where `EPSILON` is the smallest step of the number type.
It is not a relative error and not a count of last-digit steps.
The largest value in the report is 0.81, for `normal_centred` with `f32`.
The report does not cover all functions of this package, and it gives no error bound for every input.
It does not compare the results with another conjunction tool.

The batch functions are in the Rust library only.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

## Release notes

Newest first. The full list is in the [changelog](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-12):** the first release on PyPI. It has 30 functions in `f64` and `f32`, the result classes, the error classes and type hints. The Python guide has a checked example.

## Help

If you find a mistake or you have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).
For the full Python guide, read the [Python guide](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/python.md).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

