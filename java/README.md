# ricemath-conjunction for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

This library helps you study a close pass of two objects in space.
Give it their positions, velocities and position uncertainties.
It finds the closest pass and the chance of a collision.
You supply the states and covariances. The library does not propagate orbits.

## Install

Use Java 22 or later. The Java package has no third-party dependency. It uses the Foreign Function and Memory API, with no JNI.
Run Java with `--enable-native-access=ALL-UNNAMED`.

Until then, build it from the source. First build the C library, then the jar:

```sh
cargo build --release -p ricemath-conjunction-capi
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/conjunction/*.java
jar --create --file target/java/conjunction.jar -C target/java/classes .
```

Then tell the library where the C library is. Set the system property `ricemath.conjunction.lib` to the file
`target/release/libricemath_conjunction_capi.so` (the name differs on macOS and Windows; see below):

```sh
java --enable-native-access=ALL-UNNAMED -Dricemath.conjunction.lib=target/release/libricemath_conjunction_capi.so -cp target/java/conjunction.jar:. Example
```

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-conjunction</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-conjunction:0.1.2'
```

Gradle (Kotlin DSL): `implementation("com.ricemath:ricemath-conjunction:0.1.2")`.

If the registry does not have this version, build it from the source:

```sh
cargo build --release -p ricemath-conjunction-capi
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/conjunction/*.java
jar --create --file target/java/conjunction.jar -C target/java/classes .
```

The jar from Maven Central holds the C library, so you set no property.

The jar holds the native library for these platforms, at `native/<os>-<arch>/<file>`:

| Platform | Folder in the jar | File |
| --- | --- | --- |
| Linux, Intel or AMD 64 bit | `linux-x86_64` | `libricemath_conjunction_capi.so` |
| Linux, ARM 64 bit | `linux-aarch64` | `libricemath_conjunction_capi.so` |
| macOS, Intel | `macos-x86_64` | `libricemath_conjunction_capi.dylib` |
| macOS, Apple silicon | `macos-aarch64` | `libricemath_conjunction_capi.dylib` |
| Windows, Intel or AMD 64 bit | `windows-x86_64` | `ricemath_conjunction_capi.dll` |

To build the jar from the source yourself, use the steps in the Install section above. The commands are:

```sh
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/conjunction/*.java
jar --create --file target/java/conjunction.jar -C target/java/classes .
```

Save the program below as `Example.java`. Compile and run it with the jar (use `;` in place of `:` on Windows):

```sh
javac --release 22 -cp target/java/conjunction.jar Example.java
java --enable-native-access=ALL-UNNAMED -cp target/java/conjunction.jar:. Example
```

The native library loads in this order:

1. The file named by `-Dricemath.conjunction.lib`.
2. The file named by `RICEMATH_CONJUNCTION_LIB`.
3. The library in the jar, at `/native/<os>-<arch>/<filename>`.
   The os is `linux`, `macos` or `windows`; the arch is `x86_64` or `aarch64`.
4. The system library path, as used by `System.loadLibrary` and `java.library.path`.

An explicit property or environment path must name a valid library. A bad path reports an error.
If loading fails, the message names the property and the expected file name.
A packaged library is written to a private temporary folder of the process and removed at JVM exit where the operating system permits it.
A platform that the jar does not hold gives an error that names the platform and the property `ricemath.conjunction.lib`.

## Quick start

This complete program uses kilometres and seconds. Covariances use square kilometres.

```java
import com.ricemath.conjunction.Conjunction;
import com.ricemath.conjunction.ConjunctionException;
import com.ricemath.conjunction.State;
import com.ricemath.conjunction.Cov3;
import java.util.Locale;

public final class Example {
    public static void main(String[] args) {
        var first = new State(7000, 0, 0, 0, 7.5, 0);
        var second = new State(7000.1, 0.5, -0.2, 0, -7.4, 0.3);
        var covariance = new Cov3(1, 0, 0, 1, 0, 1);
        var approach = Conjunction.closestApproach(first, second);
        var plane = Conjunction.encounterPlane(first, second, covariance, covariance);
        System.out.printf(Locale.ROOT, "time: %.6g s%n", approach.t());
        System.out.printf(Locale.ROOT, "miss: %.6g km%n", approach.miss());
        System.out.printf(Locale.ROOT, "Pc: %.6g%n", Conjunction.pcFoster(plane, 0.3));
        try {
            Conjunction.normalInterval(2.0, 1.0);
        } catch (ConjunctionException error) {
            System.out.println(error.kind() + " " + error.field());
        }
    }
}
```

Output:

```text
time: 0.0338136 s
miss: 0.214616 km
Pc: 0.0219969
INVALID_INPUT hi
```

## Errors

Catch `ConjunctionException`, an unchecked exception. `kind()` is one of
`INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
Its message includes the kind, input field and reason. `field()` and `reason()` give those texts separately.
`argumentPosition()` is the zero based C input position, or -1 if the C library identifies no argument.
`code()` is the encoded C diagnostic, for interoperability. A numerical method returns a value or throws; it never returns a status.

The exception copies all C detail fields: `code`, `set`, `expected`, `found`, `index`,
`expectedValue`, `foundValue`, `field`, and `reason`.
Read a numeric field only when its bit is present in `set()`:
expected 1, found 2, index 4, expectedValue 8, foundValue 16.
Unsigned counts keep their raw bits in `long`; use `Long.toUnsignedString` for display.
All details remain valid after the call returns.
For example, the program above catches an interval whose high bound is below its low bound.
The process continues after the error.

## Number types and memory

Each numerical function has a `double` form and an overload with `float` inputs and `F32` records.
For example, `normalInterval(-1.0, 1.0)` returns `double`, and `normalInterval(-1.0f, 1.0f)` returns `float`.
Use one precision throughout a call.
Each call uses a confined Arena and copies its result before the Arena closes.
No native call data is kept after the call. Records contain only Java numbers.
Methods are safe to call from multiple threads. The native library lookup lasts for the JVM lifetime.

Choose one unit of length L and one unit of time t. Positions and radii use L, velocities L/t,
and covariance entries L². Angles use radians. Probabilities and scale factors have no unit.

## Records

Construct records with the fields below, in the order shown. Read a field with its accessor, such as `miss()`.
Each record also has an `F32` form with the same fields stored as `float`.
Vectors and state arrays of the C API are flattened into scalar record components.

| Record | Fields in constructor order | Units |
| --- | --- | --- |
| `State` | `rX, rY, rZ, vX, vY, vZ` | first three L, last three L/t |
| `Cov3` | `xx, xy, xz, yy, yz, zz` | L² |
| `Approach` | `t, miss, speed` | t, L, L/t |
| `Frame` | `xX, xY, xZ, yX, yY, yZ, zX, zY, zZ` | unitless |
| `Encounter` | `xm, zm, sxx, sxz, szz` | first two L, last three L² |
| `Principal2` | `varMajor, varMinor, angle` | L², L², radians |
| `PcMax` | `pc, k` | unitless |
| `Pair` | `lo, hi` | function result units |
| `Vec3` | `x, y, z` | function input units |

## Functions

All numerical methods are static methods of `Conjunction`. The signatures below show double precision.
Use `float` and `F32` records for the other overload.

### `closestApproach`

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

```java
Approach closestApproach(State s1, State s2)
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

### `encounterFrame`

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

```java
Frame encounterFrame(State s1, State s2)
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

### `rtnFrame`

**In plain words:** Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. Use it to say "ahead", "above" and "to the side" of an object.

```java
Frame rtnFrame(State s)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `State` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. |

**Result:** A `Frame`. Unit vectors: `x` radial (along the position), `y` transverse (`z` cross `x`), `z` normal (position cross velocity).

Errors raise `ConjunctionException`. The input limits are listed above.

### `covRtnToInertial`

**In plain words:** Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. Use it when your uncertainty comes in RTN form and the rest of your data is inertial.

```java
Cov3 covRtnToInertial(State s, Cov3 c)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `State` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. |
| `c` | `Cov3` | L^2 | Position covariance of the object, in the same axes as the output. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. |

**Result:** A `Cov3`. The covariance in inertial axes.

Errors raise `ConjunctionException`. The input limits are listed above.

### `covInertialToRtn`

**In plain words:** Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. Use it when you want to say how uncertain a position is ahead, above and to the side of the object.

```java
Cov3 covInertialToRtn(State s, Cov3 c)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s` | `State` | L, L/t | State of the object: position `r` and velocity `v`. | All six numbers must be finite. The position must not be zero and must not be parallel to the velocity. |
| `c` | `Cov3` | L^2 | Position covariance of the object, in the same axes as the output. | All parts finite; diagonal at least 0; each 2 x 2 principal minor at least 0. |

**Result:** A `Cov3`. The covariance in RTN axes.

Errors raise `ConjunctionException`. The input limits are listed above.

### `encounterPlane`

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

```java
Encounter encounterPlane(State s1, State s2, Cov3 c1, Cov3 c2)
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

### `principal2d`

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

```java
Principal2 principal2d(double sxx, double sxy, double syy)
```

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

### `mahalanobis2d`

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

```java
double mahalanobis2d(Encounter e)
```

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

### `pcSmallRadius`

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

```java
double pcSmallRadius(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

### `normalInterval`

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

```java
double normalInterval(double lo, double hi)
```

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

### `normalCentred`

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

```java
double normalCentred(double centre, double half)
```

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

### `pcFoster`

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

```java
double pcFoster(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

### `pcChan`

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

```java
double pcChan(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

### `pcEqualAreaSquare`

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

```java
double pcEqualAreaSquare(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

### `pcMaxSmallRadius`

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

```java
PcMax pcMaxSmallRadius(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

### `apsisGap`

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

```java
double apsisGap(double a1, double e1, double a2, double e2)
```

**Inputs:**
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

### `encounterDuration`

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

```java
double encounterDuration(double miss, double speed, double d)
```

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

### `pcOrientationBounds`

**In plain words:** Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. Use it when you do not know the direction of the uncertainty.

```java
Pair pcOrientationBounds(Encounter e, double r)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
| `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |

**Result:** A `Pair`. The smallest probability, then the largest, without unit. Read the two values with `lo()` and `hi()`.

Errors raise `ConjunctionException`. The input limits are listed above.

### `pcMaxMajorAxis`

**In plain words:** Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. Use it for a careful answer when the long axis is the least certain.

```java
PcMax pcMaxMajorAxis(Encounter e, double r)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
| `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |

**Result:** A `PcMax`. The largest probability and the factor `k` of the long axis where it happens.

Errors raise `ConjunctionException`. The input limits are listed above.

### `pcMaxOrientationScale`

**In plain words:** Gives the worst chance of a hit when the uncertainty can turn and can change its size. Use it for the most careful answer.

```java
PcMax pcMaxOrientationScale(Encounter e, double r)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
| `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |

**Result:** A `PcMax`. The largest probability and the factor `k` where it happens.

Errors raise `ConjunctionException`. The input limits are listed above.

### `pcSmallRadiusScaled`

**In plain words:** Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. Use it to see how the chance changes if your uncertainty is wrong.

```java
double pcSmallRadiusScaled(Encounter e, double r, double k)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
| `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
| `k` | `double` | none | Factor for the standard deviations (the covariance is multiplied by `k^2`). | Finite and greater than 0. |

**Result:** The probability of collision, a number without unit.

Errors raise `ConjunctionException`. The input limits are listed above.

### `pcDilutionScales`

**In plain words:** Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. Use it to see how far a bigger uncertainty can lower the chance of a hit.

```java
Pair pcDilutionScales(Encounter e, double r, double threshold)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | `Encounter` | L, L^2 | Encounter: miss point `xm`, `zm` and covariance `sxx`, `sxz`, `szz` in the encounter plane. | All fields finite; `sxx` and `szz` greater than 0; `sxx * szz - sxz^2` greater than 0. |
| `r` | `double` | L | Hard-body radius. | Finite and greater than 0. |
| `threshold` | `double` | none | Probability limit. | Finite and greater than 0, and not more than the largest Pc of the encounter. |

**Result:** A `Pair`. The lower factor, then the upper factor, without unit. Read the two values with `lo()` and `hi()`.

Errors raise `ConjunctionException`. The input limits are listed above.

### `normalUpperTail`

**In plain words:** Tells you how much of a bell curve lies above a value. Use it to find the chance of a very large value.

```java
double normalUpperTail(double x)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `double` | standard deviations | The value above which the tail is counted. | Not NaN. |

**Result:** The probability, from 0 to 1.

Errors raise `ConjunctionException`. The input limits are listed above.

### `normalUpperQuantile`

**In plain words:** Gives the value that has a given part of a bell curve above it. Use it to turn a chance into a distance in standard deviations.

```java
double normalUpperQuantile(double q)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `double` | none | Probability above the wanted value. | Greater than 0 and less than 1. |

**Result:** The value, in standard deviations.

Errors raise `ConjunctionException`. The input limits are listed above.

### `normalQuantile`

**In plain words:** Gives the value that has a given part of a bell curve below it. Use it to turn a chance into a distance in standard deviations.

```java
double normalQuantile(double p)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `double` | none | Probability below the wanted value. | Greater than 0 and less than 1. |

**Result:** The value, in standard deviations.

Errors raise `ConjunctionException`. The input limits are listed above.

### `ellipsoidEntryExit`

**In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the screening volume is an ellipsoid, not a sphere.

```java
Pair ellipsoidEntryExit(Vec3 dr, Vec3 dv, Vec3 axes)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dr` | `Vec3` | L | Relative position of the two objects. | Three finite numbers. |
| `dv` | `Vec3` | L/t | Relative velocity of the two objects. | Three finite numbers; not all zero. |
| `axes` | `Vec3` | L | Lengths of the three semi-axes of the ellipsoid. | Three finite numbers greater than 0. |

**Result:** A `Pair`. The entry time, then the exit time, in `t`. A time can be negative. Read the two values with `lo()` and `hi()`.

Errors raise `ConjunctionException`. The input limits are listed above.

### `ellipsoidDuration`

**In plain words:** Gives how long a straight path stays inside an ellipsoid. Use it to find the length of an encounter with a screening ellipsoid.

```java
double ellipsoidDuration(Vec3 dr, Vec3 dv, Vec3 axes)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `dr` | `Vec3` | L | Relative position of the two objects. | Three finite numbers. |
| `dv` | `Vec3` | L/t | Relative velocity of the two objects. | Three finite numbers; not all zero. |
| `axes` | `Vec3` | L | Lengths of the three semi-axes of the ellipsoid. | Three finite numbers greater than 0. |

**Result:** The time inside the ellipsoid, in `t`. It is 0 when the path misses.

Errors raise `ConjunctionException`. The input limits are listed above.

### `pcMonteCarlo`

**In plain words:** Counts how many of your random draws lead to a collision, and gives the share with a confidence range. You give the standard normal draws; the library makes none. The path is a straight relative path over all time.

```java
MonteCarlo pcMonteCarlo(State relative, double[] covariance, double r, double[] normals, double alpha)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `relative` | `State` | L, L/t | Mean relative state at a common epoch. | Six finite numbers. |
| `covariance` | `double[36]` | L^2, L^2/t, L^2/t^2 | The 6 by 6 covariance, row by row, in the order rx ry rz vx vy vz. | Symmetric and not negative definite; Java rejects another length with `IllegalArgumentException`. |
| `r` | `double` | L | Combined radius. | Finite and greater than 0. |
| `normals` | `double[]` | none | Six independent standard normals for each draw. | Finite; a multiple of 6; not empty. |
| `alpha` | `double` | none | Two-sided failure probability. Use 0.05 for 95 percent. | Greater than 0 and less than 1. |

**Result:** A `MonteCarlo`. Read `hits()`, `samples()`, `pc()`, `lo()` and `hi()`. The bounds are conservative and are valid only for independent normal draws. The single precision form takes `StateF32`, `float[]` and `float`, and gives `MonteCarloF32`.

Errors raise `ConjunctionException`. The field name tells which input is wrong.

Example:

```java
MonteCarlo m = Conjunction.pcMonteCarlo(new State(0, 0, 0, 0, 1, 0), new double[36], 1.0, new double[12], 0.05);
// hits=2, samples=2, pc=1.0, lo=0.0397 (rounded), hi=1.0
```

### `encounterPlaneRtn`

**In plain words:** Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. Use it when your covariances come in RTN form.

```java
Encounter encounterPlaneRtn(State s1, State s2, Cov3 c1Rtn, Cov3 c2Rtn)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
| `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |
| `c1_rtn` | `Cov3` | L^2 | Position covariance of object 1, in the RTN axes of `s1`. | Same limits as `c1`. |
| `c2_rtn` | `Cov3` | L^2 | Position covariance of object 2, in the RTN axes of `s2`. | Same limits as `c1`. |

**Result:** A `Encounter`. The encounter: miss point and combined covariance in the encounter plane.

Errors raise `ConjunctionException`. The input limits are listed above.

### `relativeStateRtn`

**In plain words:** Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. Use it to say where the second object is ahead, above or beside the first.

```java
State relativeStateRtn(State s1, State s2)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
| `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |

**Result:** A `State`. The relative position and the relative velocity on the RTN axes of `s1`.

Errors raise `ConjunctionException`. The input limits are listed above.

### `missVectorRtn`

**In plain words:** Gives the vector from object 1 to object 2 on the RTN axes of object 1. Use it to see on which side the miss happens.

```java
Vec3 missVectorRtn(State s1, State s2)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `s1` | `State` | L, L/t | State of object 1: position `r` and velocity `v`. | All six numbers must be finite. |
| `s2` | `State` | L, L/t | State of object 2, at the same time and in the same frame as `s1`. | All six numbers must be finite. The velocity must not equal the velocity of `s1`. |

**Result:** A `Vec3`. The relative position, in `L`, on the RTN axes of `s1`. JavaScript gives an array of three numbers.

Errors raise `ConjunctionException`. The input limits are listed above.

### `mahalanobis3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

```java
double mahalanobis3d(Vec3 r1, Vec3 r2, Cov3 c1, Cov3 c2)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r1` | `Vec3` | L | Position of object 1. | All three numbers must be finite. |
| `r2` | `Vec3` | L | Position of object 2, in the same frame. | All three numbers must be finite. |
| `c1` | `Cov3` | L^2 | Position covariance of object 1. | All six numbers must be finite. |
| `c2` | `Cov3` | L^2 | Position covariance of object 2, in the same frame. | All six numbers must be finite. `c1 + c2` must be positive definite. |

**Result:** A `double` without a unit: the distance in standard deviations. A `float` form takes `Vec3F32` and `Cov3F32`.

Errors raise `ConjunctionException` of kind `INVALID_INPUT`. `field()` is `r1`, `r2`, `c1` or `c2` for a part that is not finite (checked in this order), or `c2` when `c1 + c2` is not positive definite.

### `mahalanobis3dCombined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

```java
double mahalanobis3dCombined(Vec3 r, Cov3 c)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `Vec3` | L | Miss vector. | All three numbers must be finite. |
| `c` | `Cov3` | L^2 | Combined covariance. | All six numbers must be finite and `c` must be positive definite. |

**Result:** A `double` without a unit. A `float` form takes `Vec3F32` and `Cov3F32`.

Errors raise `ConjunctionException`; `field()` is `r` or `c`.

### `mahalanobis3dTail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

```java
double mahalanobis3dTail(double d)
```

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `d` | `double` | none | Distance in standard deviations. | Finite and at least 0. |

**Result:** A `double` in `[0, 1]`. The value at `d = 2` is 0.261464129949111. A `float` form takes a `float`.

Errors raise `ConjunctionException`; `field()` is `d`.

### `version`

Returns the native library version as a `String`. It takes no input.

### `errorKind`

Takes an encoded C diagnostic `int` and returns `ConjunctionException.Kind`. It also represents `OK`.

### `errorKindName`

Takes an encoded C diagnostic `int` and returns the C kind name as a `String`.
These two methods help callers who also use C. Numerical methods throw on failure.

## Uncertainty propagation

Plain calls do not change. A plain call keeps its name, its input order and its result, bit for bit. The
measured call is a second overload with the same name and the same input order, and it takes one
`Measured` (a value and a standard deviation) for each input. This program shows both calls side by side.

```java
import com.ricemath.conjunction.Conjunction;
import com.ricemath.conjunction.Measured;
import com.ricemath.conjunction.UncertainResult;
import java.util.Locale;

public final class Side {
    public static void main(String[] args) {
        double plain = Conjunction.normalQuantile(0.975);
        UncertainResult measured = Conjunction.normalQuantile(new Measured(0.975, 0.001));
        System.out.printf(Locale.ROOT, "plain: %.6g%n", plain);
        System.out.printf(Locale.ROOT, "measured value: %.6g%n", measured.value());
        System.out.printf(Locale.ROOT, "measured stdDev: %.6g%n", measured.stdDev());
        System.out.println("same bits: " + (Double.doubleToLongBits(plain) == Double.doubleToLongBits(measured.value())));
    }
}
```

Output:

```text
plain: 1.95996
measured value: 1.95996
measured stdDev: 0.0171101
same bits: true
```

Every function that takes real inputs has a same-name overload that takes one `Measured` per input, in the
order of the plain function, and a lower-level `...Propagate` method that takes `double[] value`,
`double[] stdDev` and an optional `double[][] correlation` (null means independent inputs). Both call the C
`_propagate` functions and return an `UncertainResult` (or `UncertainPcMax`, `UncertainPair`,
`UncertainPrincipal2` for functions with several outputs). `warnings()` and `toString()` name `near_limit`
and the affected input, and one `System.Logger` WARNING is written for each call with a warning. An output
with no single linear uncertainty is unavailable: its reads throw `ConjunctionException`; the call throws
when no output remains. The Java methods are made by `python3 -I tools/gen_java_uncertain.py`.

## C coverage

Every function in the C header has a Java method. No C function is excluded.
The current C header has no slice or callback functions.
The Rust batch helpers are outside that header and therefore outside this binding:

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch.

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

Use a Java loop for batch calculations.

## Release notes

Version 0.1.0: Java 22 FFM access to all 30 C numerical functions in double and single precision,
with immutable records, error details and the native library version.

## Help

Read the [Java source and tests](https://github.com/ricemath/ricemath-conjunction/tree/main/java)
and the [C library page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
