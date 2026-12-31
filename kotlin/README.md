# ricemath-conjunction for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

This library helps you study a close pass of two objects in space.
Give it their positions, velocities and position uncertainties.
It finds the closest pass and the chance of a collision.
You supply the states and covariances. The library does not propagate orbits.

The Kotlin package is a thin layer over the Java package. It adds named arguments, default arguments
and KDoc. It does no calculation. The C library does all the work.

## Install

Use a desktop or server JVM with Java 22 or later. The package does not run on Android.
The Kotlin package has no third-party dependency. Run Java with `--enable-native-access=ALL-UNNAMED`.

Build it from the source folder with `javac` and `kotlinc`. First build the C library, then the Java
classes, then the Kotlin classes:

```sh
cargo build --release -p ricemath-conjunction-capi
mkdir -p target/kotlin/java target/kotlin/main
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/conjunction/*.java
kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin/*.kt
```

Compile your program in the same way, with `target/kotlin/java` and `target/kotlin/main` in the class path.
Tell the package where the C library is: set the system property `ricemath.conjunction.lib` to the file
`target/release/libricemath_conjunction_capi.so` (the file name differs on macOS and Windows). Run the example below
(use `;` in place of `:` on Windows; `kotlin-stdlib.jar` is in the `lib` folder of your Kotlin install):

```sh
kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/main Example.kt -d target/kotlin/example
java --enable-native-access=ALL-UNNAMED -Dricemath.conjunction.lib=target/release/libricemath_conjunction_capi.so -cp target/kotlin/java:target/kotlin/main:target/kotlin/example:path/to/kotlin-stdlib.jar ExampleKt
```

## Quick start

This complete program uses kilometres and seconds. Covariances use square kilometres.
The last part shows a result with a standard deviation.

```kotlin
import com.ricemath.conjunction.kotlin.ConjunctionException
import com.ricemath.conjunction.kotlin.closestApproach
import com.ricemath.conjunction.kotlin.cov3
import com.ricemath.conjunction.kotlin.encounterPlane
import com.ricemath.conjunction.kotlin.measured
import com.ricemath.conjunction.kotlin.normalInterval
import com.ricemath.conjunction.kotlin.pcFoster
import com.ricemath.conjunction.kotlin.state
import java.util.Locale

fun main() {
    val first = state(rX = 7000.0, rY = 0.0, rZ = 0.0, vX = 0.0, vY = 7.5, vZ = 0.0)
    val second = state(rX = 7000.1, rY = 0.5, rZ = -0.2, vX = 0.0, vY = -7.4, vZ = 0.3)
    val covariance = cov3(xx = 1.0, yy = 1.0, zz = 1.0)
    val approach = closestApproach(s1 = first, s2 = second)
    val plane = encounterPlane(s1 = first, s2 = second, c1 = covariance, c2 = covariance)
    println(String.format(Locale.ROOT, "time: %.6g s", approach.t))
    println(String.format(Locale.ROOT, "miss: %.6g km", approach.miss))
    println(String.format(Locale.ROOT, "Pc: %.6g", pcFoster(e = plane, r = 0.3)))
    val uncertain = pcFoster(
        xm = measured(2.0, 0.1), zm = measured(1.0, 0.1), sxx = measured(1.0, 0.05),
        sxz = measured(0.2, 0.01), szz = measured(0.5, 0.02), r = measured(0.3, 0.01),
    )
    println(String.format(Locale.ROOT, "Pc with std dev: %.4g +- %.2g", uncertain.value(), uncertain.stdDev()))
    println("notes: " + uncertain.warnings().size)
    try {
        normalInterval(lo = 2.0, hi = 1.0)
    } catch (error: ConjunctionException) {
        println("${error.kind()} ${error.field()}")
    }
}
```

Output:

```text
time: 0.0338136 s
miss: 0.214616 km
Pc: 0.0219969
Pc with std dev: 0.006170 +- 0.0014
notes: 0
INVALID_INPUT hi
```

## Errors

A bad input throws `ConjunctionException`, an unchecked exception. `kind()` is one of
`INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, or `UNKNOWN_ERROR`.
Its message includes the kind, the input field and the reason. `field()` and `reason()` give those texts separately.
`argumentPosition()` is the zero based input position, or -1 if the C library names no argument.
`code()` is the encoded C diagnostic. A function returns a value or throws; it never returns a status.
In the example, the last call throws because the high bound is below the low bound. The program goes on after the error.

## Results with a standard deviation

Give a `Measured` input (made with `measured(value, stdDev)`; `stdDev` is 0.0 when you omit it) to the call
of the same name, and the call returns an `UncertainResult`. Read it with:

- `value()`: the result value.
- `stdDev()`: the standard deviation of the result, in the unit of the value.
- `gradient()`: how the result changes with each input.
- `warnings()`: the notes. A note of kind `near_limit` names an input that is near a limit of the method; read the
  standard deviation with care.
- `isAvailable()`: false when no single linear standard deviation exists. Then `value()`, `stdDev()` and
  `gradient()` throw an exception of kind `UNAVAILABLE`, and the reason is in `reason()`.

The calls with the name `...Propagate` take arrays of values and standard deviations, and an optional
correlation matrix (`correlation`, default `null`: independent inputs).

## Number types

Each numerical function has a `Double` form and a `Float` form. The `Float` form takes and gives the `F32`
records, for example `StateF32`. Use one precision in one call. Results are the Java records, so you read a
field by its name, such as `approach.miss`.

Choose one unit of length L and one unit of time t. Positions and radii use L, velocities L/t, and covariance
entries L squared. Angles use radians. Probabilities and scale factors have no unit.

## Functions

The table has one line for each function. The `Float` and `Measured` forms share the line of the function.
Functions that have no Kotlin call are in the last lines of the table, with the reason.

<!-- BEGIN FUNCTION TABLE (python3 -I tools/gen_kotlin.py) -->

| Function | Inputs (unit) | Result (unit) |
| --- | --- | --- |
| `closestApproach` | `s1`: State (L and L/t); `s2`: State (L and L/t) | Approach (t, L, L/t). Forms: Float and Double. |
| `encounterFrame` | `s1`: State (L and L/t); `s2`: State (L and L/t) | Frame (none). Forms: Float and Double. |
| `rtnFrame` | `s`: State (L and L/t) | Frame (none). Forms: Float and Double. |
| `covRtnToInertial` | `s`: State (L and L/t); `c`: Cov3 (L squared) | Cov3 (L squared). Forms: Float and Double. |
| `covInertialToRtn` | `s`: State (L and L/t); `c`: Cov3 (L squared) | Cov3 (L squared). Forms: Float and Double. |
| `encounterPlane` | `s1`: State (L and L/t); `s2`: State (L and L/t); `c1`: Cov3 (L squared); `c2`: Cov3 (L squared) | Encounter (L and L squared). Forms: Float and Double. |
| `principal2d` | `sxx`: Double (L squared); `sxy`: Double (L squared); `syy`: Double (L squared) | Principal2 (L squared, L squared, radians). Forms: Float and Double, Measured. |
| `mahalanobis2d` | `e`: Encounter (L and L squared) | Double (none). Forms: Float and Double. |
| `pcSmallRadius` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (none). Forms: Float and Double, Measured. |
| `normalInterval` | `lo`: Double (unit of the variable); `hi`: Double (unit of the variable) | Double (none). Forms: Float and Double, Measured. |
| `normalCentred` | `centre`: Double (unit of the variable); `half`: Double (unit of the variable) | Double (none). Forms: Float and Double, Measured. |
| `pcFoster` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (none). Forms: Float and Double, Measured. |
| `pcChan` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (none). Forms: Float and Double, Measured. |
| `pcEqualAreaSquare` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (none). Forms: Float and Double, Measured. |
| `pcMaxSmallRadius` | `e`: Encounter (L and L squared); `r`: Double (L) | PcMax (none). Forms: Float and Double, Measured. |
| `apsisGap` | `a1`: Double (L); `e1`: Double (none); `a2`: Double (L); `e2`: Double (none) | Double (L). Forms: Float and Double, Measured. |
| `encounterDuration` | `miss`: Double (L); `speed`: Double (L/t); `d`: Double (L) | Double (t). Forms: Float and Double, Measured. |
| `pcOrientationBounds` | `e`: Encounter (L and L squared); `r`: Double (L) | Pair (unit of the result). Forms: Float and Double, Measured. |
| `pcMaxMajorAxis` | `e`: Encounter (L and L squared); `r`: Double (L) | PcMax (none). Forms: Float and Double, Measured. |
| `pcMaxOrientationScale` | `e`: Encounter (L and L squared); `r`: Double (L) | PcMax (none). Forms: Float and Double, Measured. |
| `pcSmallRadiusScaled` | `e`: Encounter (L and L squared); `r`: Double (L); `k`: Double (none) | Double (none). Forms: Float and Double, Measured. |
| `pcDilutionScales` | `e`: Encounter (L and L squared); `r`: Double (L); `threshold`: Double (none) | Pair (unit of the result). Forms: Float and Double, Measured. |
| `normalUpperTail` | `x`: Double (none) | Double (none). Forms: Float and Double, Measured. |
| `normalUpperQuantile` | `q`: Double (none) | Double (none). Forms: Float and Double, Measured. |
| `normalQuantile` | `p`: Double (none) | Double (none). Forms: Float and Double, Measured. |
| `ellipsoidEntryExit` | `dr`: Vec3 (unit of the input); `dv`: Vec3 (unit of the input); `axes`: Vec3 (unit of the input) | Pair (unit of the result). Forms: Float and Double. |
| `ellipsoidDuration` | `dr`: Vec3 (unit of the input); `dv`: Vec3 (unit of the input); `axes`: Vec3 (unit of the input) | Double (t). Forms: Float and Double. |
| `pcMonteCarlo` | `relative`: State (L and L/t); `covariance`: DoubleArray (none); `r`: Double (L); `normals`: DoubleArray (none); `alpha`: Double (none) | MonteCarlo (counts and none). Forms: Float and Double. |
| `encounterPlaneRtn` | `s1`: State (L and L/t); `s2`: State (L and L/t); `c1Rtn`: Cov3 (L squared); `c2Rtn`: Cov3 (L squared) | Encounter (L and L squared). Forms: Float and Double. |
| `relativeStateRtn` | `s1`: State (L and L/t); `s2`: State (L and L/t) | State (L and L/t). Forms: Float and Double. |
| `missVectorRtn` | `s1`: State (L and L/t); `s2`: State (L and L/t) | Vec3 (unit of the input). Forms: Float and Double. |
| `mahalanobis3d` | `r1`: Vec3 (unit of the input); `r2`: Vec3 (unit of the input); `c1`: Cov3 (L squared); `c2`: Cov3 (L squared) | Double (none). Forms: Float and Double. |
| `mahalanobis3dCombined` | `r`: Vec3 (unit of the input); `c`: Cov3 (L squared) | Double (none). Forms: Float and Double. |
| `mahalanobis3dTail` | `d`: Double (L) | Double (none). Forms: Float and Double. |
| `version` | none | String (text). |
| `errorKind` | `code`: Int (none) | ErrorKind (none). |
| `errorKindName` | `code`: Int (none) | String (none). |
| `pcFosterPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `pcChanPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `pcSmallRadiusPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `principal2dPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainPrincipal2 (none). |
| `normalIntervalPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `normalCentredPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `normalUpperTailPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `normalUpperQuantilePropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `normalQuantilePropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `apsisGapPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (L). |
| `encounterDurationPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (t). |
| `pcMaxSmallRadiusPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainPcMax (none). |
| `pcMaxMajorAxisPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainPcMax (none). |
| `pcMaxOrientationScalePropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainPcMax (none). |
| `pcOrientationBoundsPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainPair (none). |
| `pcEqualAreaSquarePropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `pcSmallRadiusScaledPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainResult (none). |
| `pcDilutionScalesPropagate` | `value`: DoubleArray (none); `stdDev`: DoubleArray (none); `correlation`: Array<DoubleArray> (none) | UncertainPair (none). |
| `apsisGapF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `apsisGapI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `apsisGapPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `apsisGapRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `apsisGapUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `closestApproachPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `covInertialToRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `covRtnToInertialPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `ellipsoidDurationPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `ellipsoidEntryExitPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterDurationF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `encounterDurationI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `encounterDurationPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterDurationRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `encounterDurationUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `encounterFramePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterPlanePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterPlaneRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `mahalanobis2dPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `mahalanobis3dTailI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `mahalanobis3dTailRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `missVectorRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalCentredF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalCentredI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalCentredPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalCentredRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalCentredUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalIntervalF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalIntervalI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalIntervalPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalIntervalRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalIntervalUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalQuantileF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalQuantileI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalQuantilePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalQuantileRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalQuantileUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperQuantileF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperQuantileI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalUpperQuantilePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalUpperQuantileRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalUpperQuantileUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperTailF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperTailI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalUpperTailPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalUpperTailRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `normalUpperTailUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `noteText` | none | No Kotlin call: the Java package has no public method that calls this function. |
| `pcChanF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcChanI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcChanPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcChanRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcChanUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcDilutionScalesF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcDilutionScalesI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcDilutionScalesPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcDilutionScalesRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcDilutionScalesUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcEqualAreaSquareF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcEqualAreaSquareI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcEqualAreaSquarePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcEqualAreaSquareRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcEqualAreaSquareUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcFosterF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcFosterI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcFosterPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcFosterRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcFosterUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxMajorAxisF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxMajorAxisI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcMaxMajorAxisPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcMaxMajorAxisRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcMaxMajorAxisUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxOrientationScaleF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxOrientationScaleI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcMaxOrientationScalePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcMaxOrientationScaleRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcMaxOrientationScaleUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxSmallRadiusF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxSmallRadiusI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcMaxSmallRadiusPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcMaxSmallRadiusRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcMaxSmallRadiusUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcOrientationBoundsF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcOrientationBoundsI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcOrientationBoundsPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcOrientationBoundsRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcOrientationBoundsUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcSmallRadiusPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcSmallRadiusRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcSmallRadiusScaledF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusScaledI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcSmallRadiusScaledPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcSmallRadiusScaledRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `pcSmallRadiusScaledUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `principal2dF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `principal2dI64` | none | No Kotlin call: the forms of this language come with its own task. |
| `principal2dPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `principal2dRatio` | none | No Kotlin call: the forms of this language come with its own task. |
| `principal2dUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `relativeStateRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `rtnFramePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `apsisGapBatch` | none | No Kotlin call: the C library has no function for this call. |
| `encounterDurationBatch` | none | No Kotlin call: the C library has no function for this call. |
| `batchKernel` | none | No Kotlin call: the C library has no function for this call. |
| `mahalanobis3dBatch` | none | No Kotlin call: the C library has no function for this call. |

<!-- END FUNCTION TABLE -->

## Function details

<!-- BEGIN FUNCTION SECTIONS (python3 -I tools/gen_kotlin.py) -->

### `closestApproach`

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

```kotlin
fun closestApproach(s1: State, s2: State): Approach
fun closestApproach(s1: StateF32, s2: StateF32): ApproachF32
```

### `encounterFrame`

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

```kotlin
fun encounterFrame(s1: State, s2: State): Frame
fun encounterFrame(s1: StateF32, s2: StateF32): FrameF32
```

### `rtnFrame`

**In plain words:** Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. Use it to say "ahead", "above" and "to the side" of an object.

```kotlin
fun rtnFrame(s: State): Frame
fun rtnFrame(s: StateF32): FrameF32
```

### `covRtnToInertial`

**In plain words:** Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. Use it when your uncertainty comes in RTN form and the rest of your data is inertial.

```kotlin
fun covRtnToInertial(s: State, c: Cov3): Cov3
fun covRtnToInertial(s: StateF32, c: Cov3F32): Cov3F32
```

### `covInertialToRtn`

**In plain words:** Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. Use it when you want to say how uncertain a position is ahead, above and to the side of the object.

```kotlin
fun covInertialToRtn(s: State, c: Cov3): Cov3
fun covInertialToRtn(s: StateF32, c: Cov3F32): Cov3F32
```

### `encounterPlane`

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

```kotlin
fun encounterPlane(s1: State, s2: State, c1: Cov3, c2: Cov3): Encounter
fun encounterPlane(s1: StateF32, s2: StateF32, c1: Cov3F32, c2: Cov3F32): EncounterF32
```

### `principal2d`

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

```kotlin
fun principal2d(sxx: Double, sxy: Double, syy: Double): Principal2
fun principal2d(sxx: Float, sxy: Float, syy: Float): Principal2F32
fun principal2d(sxx: Measured, sxy: Measured, syy: Measured): UncertainPrincipal2
```

### `mahalanobis2d`

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

```kotlin
fun mahalanobis2d(e: Encounter): Double
fun mahalanobis2d(e: EncounterF32): Float
```

### `pcSmallRadius`

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

```kotlin
fun pcSmallRadius(e: Encounter, r: Double): Double
fun pcSmallRadius(e: EncounterF32, r: Float): Float
fun pcSmallRadius(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult
```

### `normalInterval`

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

```kotlin
fun normalInterval(lo: Double, hi: Double): Double
fun normalInterval(lo: Float, hi: Float): Float
fun normalInterval(lo: Measured, hi: Measured): UncertainResult
```

### `normalCentred`

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

```kotlin
fun normalCentred(centre: Double, half: Double): Double
fun normalCentred(centre: Float, half: Float): Float
fun normalCentred(centre: Measured, half: Measured): UncertainResult
```

### `pcFoster`

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

```kotlin
fun pcFoster(e: Encounter, r: Double): Double
fun pcFoster(e: EncounterF32, r: Float): Float
fun pcFoster(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult
```

### `pcChan`

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

```kotlin
fun pcChan(e: Encounter, r: Double): Double
fun pcChan(e: EncounterF32, r: Float): Float
fun pcChan(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult
```

### `pcEqualAreaSquare`

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

```kotlin
fun pcEqualAreaSquare(e: Encounter, r: Double): Double
fun pcEqualAreaSquare(e: EncounterF32, r: Float): Float
fun pcEqualAreaSquare(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult
```

### `pcMaxSmallRadius`

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

```kotlin
fun pcMaxSmallRadius(e: Encounter, r: Double): PcMax
fun pcMaxSmallRadius(e: EncounterF32, r: Float): PcMaxF32
fun pcMaxSmallRadius(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPcMax
```

### `apsisGap`

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

```kotlin
fun apsisGap(a1: Double, e1: Double, a2: Double, e2: Double): Double
fun apsisGap(a1: Float, e1: Float, a2: Float, e2: Float): Float
fun apsisGap(a1: Measured, e1: Measured, a2: Measured, e2: Measured): UncertainResult
```

### `encounterDuration`

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

```kotlin
fun encounterDuration(miss: Double, speed: Double, d: Double): Double
fun encounterDuration(miss: Float, speed: Float, d: Float): Float
fun encounterDuration(miss: Measured, speed: Measured, d: Measured): UncertainResult
```

### `pcOrientationBounds`

**In plain words:** Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. Use it when you do not know the direction of the uncertainty.

```kotlin
fun pcOrientationBounds(e: Encounter, r: Double): Pair
fun pcOrientationBounds(e: EncounterF32, r: Float): PairF32
fun pcOrientationBounds(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPair
```

### `pcMaxMajorAxis`

**In plain words:** Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. Use it for a careful answer when the long axis is the least certain.

```kotlin
fun pcMaxMajorAxis(e: Encounter, r: Double): PcMax
fun pcMaxMajorAxis(e: EncounterF32, r: Float): PcMaxF32
fun pcMaxMajorAxis(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPcMax
```

### `pcMaxOrientationScale`

**In plain words:** Gives the worst chance of a hit when the uncertainty can turn and can change its size. Use it for the most careful answer.

```kotlin
fun pcMaxOrientationScale(e: Encounter, r: Double): PcMax
fun pcMaxOrientationScale(e: EncounterF32, r: Float): PcMaxF32
fun pcMaxOrientationScale(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPcMax
```

### `pcSmallRadiusScaled`

**In plain words:** Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. Use it to see how the chance changes if your uncertainty is wrong.

```kotlin
fun pcSmallRadiusScaled(e: Encounter, r: Double, k: Double): Double
fun pcSmallRadiusScaled(e: EncounterF32, r: Float, k: Float): Float
fun pcSmallRadiusScaled(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured, k: Measured): UncertainResult
```

### `pcDilutionScales`

**In plain words:** Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. Use it to see how far a bigger uncertainty can lower the chance of a hit.

```kotlin
fun pcDilutionScales(e: Encounter, r: Double, threshold: Double): Pair
fun pcDilutionScales(e: EncounterF32, r: Float, threshold: Float): PairF32
fun pcDilutionScales(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured, threshold: Measured): UncertainPair
```

### `normalUpperTail`

**In plain words:** Tells you how much of a bell curve lies above a value. Use it to find the chance of a very large value.

```kotlin
fun normalUpperTail(x: Double): Double
fun normalUpperTail(x: Float): Float
fun normalUpperTail(x: Measured): UncertainResult
```

### `normalUpperQuantile`

**In plain words:** Gives the value that has a given part of a bell curve above it. Use it to turn a chance into a distance in standard deviations.

```kotlin
fun normalUpperQuantile(q: Double): Double
fun normalUpperQuantile(q: Float): Float
fun normalUpperQuantile(q: Measured): UncertainResult
```

### `normalQuantile`

**In plain words:** Gives the value that has a given part of a bell curve below it. Use it to turn a chance into a distance in standard deviations.

```kotlin
fun normalQuantile(p: Double): Double
fun normalQuantile(p: Float): Float
fun normalQuantile(p: Measured): UncertainResult
```

### `ellipsoidEntryExit`

**In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the screening volume is an ellipsoid, not a sphere.

```kotlin
fun ellipsoidEntryExit(dr: Vec3, dv: Vec3, axes: Vec3): Pair
fun ellipsoidEntryExit(dr: Vec3F32, dv: Vec3F32, axes: Vec3F32): PairF32
```

### `ellipsoidDuration`

**In plain words:** Gives how long a straight path stays inside an ellipsoid. Use it to find the length of an encounter with a screening ellipsoid.

```kotlin
fun ellipsoidDuration(dr: Vec3, dv: Vec3, axes: Vec3): Double
fun ellipsoidDuration(dr: Vec3F32, dv: Vec3F32, axes: Vec3F32): Float
```

### `pcMonteCarlo`

**In plain words:** Counts how many of your random draws lead to a collision, and gives the share with a confidence range. You give the standard normal draws; the library makes none. The path is a straight relative path over all time.

```kotlin
fun pcMonteCarlo(relative: State, covariance: DoubleArray, r: Double, normals: DoubleArray, alpha: Double): MonteCarlo
fun pcMonteCarlo(relative: StateF32, covariance: FloatArray, r: Float, normals: FloatArray, alpha: Float): MonteCarloF32
```

### `encounterPlaneRtn`

**In plain words:** Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. Use it when your covariances come in RTN form.

```kotlin
fun encounterPlaneRtn(s1: State, s2: State, c1Rtn: Cov3, c2Rtn: Cov3): Encounter
fun encounterPlaneRtn(s1: StateF32, s2: StateF32, c1Rtn: Cov3F32, c2Rtn: Cov3F32): EncounterF32
```

### `relativeStateRtn`

**In plain words:** Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. Use it to say where the second object is ahead, above or beside the first.

```kotlin
fun relativeStateRtn(s1: State, s2: State): State
fun relativeStateRtn(s1: StateF32, s2: StateF32): StateF32
```

### `missVectorRtn`

**In plain words:** Gives the vector from object 1 to object 2 on the RTN axes of object 1. Use it to see on which side the miss happens.

```kotlin
fun missVectorRtn(s1: State, s2: State): Vec3
fun missVectorRtn(s1: StateF32, s2: StateF32): Vec3F32
```

### `mahalanobis3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

```kotlin
fun mahalanobis3d(r1: Vec3, r2: Vec3, c1: Cov3, c2: Cov3): Double
fun mahalanobis3d(r1: Vec3F32, r2: Vec3F32, c1: Cov3F32, c2: Cov3F32): Float
```

### `mahalanobis3dCombined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

```kotlin
fun mahalanobis3dCombined(r: Vec3, c: Cov3): Double
fun mahalanobis3dCombined(r: Vec3F32, c: Cov3F32): Float
```

### `mahalanobis3dTail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

```kotlin
fun mahalanobis3dTail(d: Double): Double
fun mahalanobis3dTail(d: Float): Float
```


<!-- END FUNCTION SECTIONS -->

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
