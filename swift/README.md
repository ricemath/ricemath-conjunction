# ricemath-conjunction for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

This page is for the Swift package of ricemath-conjunction. The package calls the C library from Swift 6 on Linux.
It finds the closest approach of two objects in space, builds the encounter plane, and gives the probability of
collision (Pc) by several methods. It also gives the standard deviation of a result.

The parts for iPhone and Mac are not in this release. This release is for Linux only.

## Install

The package is not in a Swift package index. Build the C library with cargo, then use the `swift/` folder as a path
dependency.

```sh
cargo build --release -p ricemath-conjunction-capi
```

This makes `target/release/libricemath_conjunction_capi.so`. In the `Package.swift` of your program, add the
folder of the package and the product:

```swift
dependencies: [.package(path: "../ricemath-conjunction/swift")],
targets: [.executableTarget(name: "App", dependencies: [
    .product(name: "RiceMathConjunction", package: "swift")])]
```

The name of the package is the name of its folder. Change `package: "swift"` if you use another folder.
Tell the linker where the C library is, and tell the program where to find it at run time:

```sh
swift build -Xlinker -L../ricemath-conjunction/target/release -Xlinker -rpath -Xlinker ../ricemath-conjunction/target/release
```

Use the absolute path for the rpath when you move the program.

## Quick start

This complete program uses kilometres and seconds. Covariances use square kilometres.
The last parts show a result with a standard deviation, and an error.

```swift
import Foundation
import RiceMathConjunction

do {
    let first = State(r: SIMD3(7000.0, 0.0, 0.0), v: SIMD3(0.0, 7.5, 0.0))
    let second = State(r: SIMD3(7000.1, 0.5, -0.2), v: SIMD3(0.0, -7.4, 0.3))
    let covariance = Cov3(xx: 1.0, xy: 0.0, xz: 0.0, yy: 1.0, yz: 0.0, zz: 1.0)
    let approach = try closestApproach(first, second)
    let plane = try encounterPlane(first, second, covariance, covariance)
    print(String(format: "time: %.6g s", approach.t))
    print(String(format: "miss: %.6g km", approach.miss))
    print(String(format: "Pc: %.6g", try pcFoster(plane, 0.3)))
    let encounter = MeasuredEncounter(
        xm: Measured(value: 2.0, stdDev: 0.1), zm: Measured(value: 1.0, stdDev: 0.1),
        sxx: Measured(value: 1.0, stdDev: 0.05), sxz: Measured(value: 0.2, stdDev: 0.01),
        szz: Measured(value: 0.5, stdDev: 0.02))
    let uncertain = try pcFoster(encounter, Measured(value: 0.3, stdDev: 0.01))
    print(String(format: "Pc with std dev: %.4g +- %.2g", uncertain.value, uncertain.stdDev))
    print("note code: \(uncertain.note)")
} catch {
    print("unexpected error: \(error)")
}

do {
    _ = try normalInterval(2.0, 1.0)
} catch let error as ConjunctionError {
    print("\(error.kind) \(error.field)")
} catch {
    print("unexpected error: \(error)")
}
```

Output:

```text
time: 0.0338136 s
miss: 0.214616 km
Pc: 0.0219969
Pc with std dev: 0.00617 +- 0.0014
note code: 0
invalidInput hi
```

## Errors

A bad input makes the call throw a `ConjunctionError`. Catch it with `catch let error as ConjunctionError`.
`error.kind` is an `ErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic`, `unknownError`
or `unavailable`. `error.field` names the input, `error.reason` gives the reason in English, `error.argument` is the
one-based position of the argument (0 when none), and `error.status` is the code of the C call.
A call returns a value or throws; it never returns a status. In the example, the last call throws because the high
bound is below the low bound. The program goes on after the error.

## Results with a standard deviation

Give `Measured` inputs (`Measured(value:stdDev:)`; `stdDev` is 0 when you omit it) to the call of the same name.
The call returns a `MeasuredOut`, or a struct of them. Each one has `value`, `stdDev` and `note`.
A `note` of 0 means a clean result. Read the text of a note with `noteText(note)`. A note of kind 1 means a valid
result that is near a limit: look at it with care. A note of kind 2 means that there is no single standard deviation:
`value` and `stdDev` are NaN, and the other outputs of the call stay valid. The note is the kind plus 256 times the
one-based position of the input, or the kind alone when no input is named.

## Number types

Each call has a `Double` form and a `Float` form. The `Float` form uses the types with the end `F32`
(`StateF32`, `EncounterF32` and so on). The structs are `Sendable`. A call keeps no state, so you can call it from
many threads. A vector is a `SIMD3`.

## Functions

The table has one line for each function. The `Float` and uncertain forms share the line.
L is the unit of length that you choose, and t is the unit of time. Speeds are L/t. Angles are radians.

<!-- BEGIN FUNCTION TABLE (python3 -I tools/gen_swift.py) -->

| Function | Inputs (unit) | Result (unit) |
| --- | --- | --- |
| `closestApproach` | `s1`: State (L and L/t); `s2`: State (L and L/t) | Approach (time, length and speed). Forms: Double and Float. |
| `encounterFrame` | `s1`: State (L and L/t); `s2`: State (L and L/t) | Frame (dimensionless encounter axes). Forms: Double and Float. |
| `rtnFrame` | `s`: State (L and L/t) | Frame (dimensionless RTN axes). Forms: Double and Float. |
| `covRtnToInertial` | `s`: State (L and L/t); `c`: Cov3 (L squared) | Cov3 (inertial covariance in L^2). Forms: Double and Float. |
| `covInertialToRtn` | `s`: State (L and L/t); `c`: Cov3 (L squared) | Cov3 (RTN covariance in L^2). Forms: Double and Float. |
| `encounterPlane` | `s1`: State (L and L/t); `s2`: State (L and L/t); `c1`: Cov3 (L squared); `c2`: Cov3 (L squared) | Encounter (encounter plane offsets and covariance in L and L^2). Forms: Double and Float. |
| `principal2d` | `sxx`: Double (L squared); `sxy`: Double (L squared); `syy`: Double (L squared) | Principal2 (principal variances in L^2 and angle in radians). Forms: Double and Float, and Measured with a standard deviation. |
| `mahalanobis2d` | `e`: Encounter (L and L squared) | Double (squared Mahalanobis distance, dimensionless). Forms: Double and Float. |
| `pcSmallRadius` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (small-radius probability, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `normalInterval` | `lo`: Double (unit of the variable); `hi`: Double (unit of the variable) | Double (normal probability of an interval, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `normalCentred` | `centre`: Double (unit of the variable); `half`: Double (unit of the variable) | Double (normal probability of a centred interval, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcFoster` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (Foster collision probability, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcChan` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (Chan collision probability, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcEqualAreaSquare` | `e`: Encounter (L and L squared); `r`: Double (L) | Double (equal-area square collision probability, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcMaxSmallRadius` | `e`: Encounter (L and L squared); `r`: Double (L) | PcMax (maximum probability and scale, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `apsisGap` | `a1`: Double (L); `e1`: Double (none); `a2`: Double (L); `e2`: Double (none) | Double (apsis gap in L). Forms: Double and Float, and Measured with a standard deviation. |
| `encounterDuration` | `miss`: Double (L); `speed`: Double (L/t); `d`: Double (L) | Double (encounter duration in t). Forms: Double and Float, and Measured with a standard deviation. |
| `pcOrientationBounds` | `e`: Encounter (L and L squared); `r`: Double (L) | Pair (smallest and largest probability over rotations, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcMaxMajorAxis` | `e`: Encounter (L and L squared); `r`: Double (L) | PcMax (maximum probability and scale with the major axis, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcMaxOrientationScale` | `e`: Encounter (L and L squared); `r`: Double (L) | PcMax (maximum probability and scale over orientation, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcSmallRadiusScaled` | `e`: Encounter (L and L squared); `r`: Double (L); `k`: Double (none) | Double (scaled small-radius probability, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `pcDilutionScales` | `e`: Encounter (L and L squared); `r`: Double (L); `threshold`: Double (none) | Pair (dilution scales at a probability threshold, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `normalUpperTail` | `x`: Double (none) | Double (normal upper tail probability, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `normalUpperQuantile` | `q`: Double (none) | Double (normal upper quantile, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `normalQuantile` | `p`: Double (none) | Double (normal quantile, dimensionless). Forms: Double and Float, and Measured with a standard deviation. |
| `ellipsoidEntryExit` | `dr`: Vec3 (unit of the input); `dv`: Vec3 (unit of the input); `axes`: Vec3 (unit of the input) | Pair (entry and exit times in t). Forms: Double and Float. |
| `ellipsoidDuration` | `dr`: Vec3 (unit of the input); `dv`: Vec3 (unit of the input); `axes`: Vec3 (unit of the input) | Double (duration inside the ellipsoid in t). Forms: Double and Float. |
| `encounterPlaneRtn` | `s1`: State (L and L/t); `s2`: State (L and L/t); `c1Rtn`: Cov3 (L squared); `c2Rtn`: Cov3 (L squared) | Encounter (encounter plane offsets and covariance from RTN covariances in L and L^2). Forms: Double and Float. |
| `relativeStateRtn` | `s1`: State (L and L/t); `s2`: State (L and L/t) | State (relative state on RTN axes in L and L/t). Forms: Double and Float. |
| `missVectorRtn` | `s1`: State (L and L/t); `s2`: State (L and L/t) | Vec3 (miss vector on RTN axes in L). Forms: Double and Float. |
| `mahalanobis3d` | `r1`: Vec3 (unit of the input); `r2`: Vec3 (unit of the input); `c1`: Cov3 (L squared); `c2`: Cov3 (L squared) | Double (distance in standard deviations between two states with covariances, dimensionless). Forms: Double and Float. |
| `mahalanobis3dCombined` | `r`: Vec3 (unit of the input); `c`: Cov3 (L squared) | Double (distance in standard deviations for one miss vector and one combined covariance, dimensionless). Forms: Double and Float. |
| `mahalanobis3dTail` | `d`: Double (L) | Double (chance that a three-dimensional normal error is at least d standard deviations long, dimensionless). Forms: Double and Float. |
| `pcMonteCarlo` | `relative`: State (L and L/t); `covariance`: [Double] (L squared); `r`: Double (L); `normals`: [Double] (none); `alpha`: Double (none) | MonteCarlo (counts and none). Forms: Double and Float. |
| `version` | none | String (none). |
| `errorKind` | `code`: Int32 (none) | ErrorKind (none). |
| `errorKindName` | `code`: Int32 (none) | String (none). |
| `noteText` | `note`: Int32 (none) | String (none). |
| `pcFosterPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcChanPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcSmallRadiusPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `principal2dPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `normalIntervalPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `normalCentredPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `normalUpperTailPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `normalUpperQuantilePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `normalQuantilePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `apsisGapPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `encounterDurationPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcMaxSmallRadiusPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcMaxMajorAxisPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcMaxOrientationScalePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcOrientationBoundsPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcEqualAreaSquarePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcSmallRadiusScaledPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `pcDilutionScalesPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `closestApproachPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `encounterFramePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `rtnFramePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `covRtnToInertialPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `covInertialToRtnPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `encounterPlaneRtnPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `encounterPlanePropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `relativeStateRtnPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `missVectorRtnPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `mahalanobis2dPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `ellipsoidEntryExitPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `ellipsoidDurationPropagatePropagate` | none | No Swift call: the Swift package calls the measured form, a value with a standard deviation, not the array form. |
| `apsisGapBatch` | none | No Swift call: the C library has no function for this call. |
| `encounterDurationBatch` | none | No Swift call: the C library has no function for this call. |
| `batchKernel` | none | No Swift call: the C library has no function for this call. |
| `mahalanobis3dBatch` | none | No Swift call: the C library has no function for this call. |

<!-- END FUNCTION TABLE -->

## Function details

<!-- BEGIN FUNCTION SECTIONS (python3 -I tools/gen_swift.py) -->

### `closestApproach`

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

```swift
public func closestApproach(_ s1: State, _ s2: State) throws -> Approach
public func closestApproach(_ s1: StateF32, _ s2: StateF32) throws -> ApproachF32
```

### `encounterFrame`

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

```swift
public func encounterFrame(_ s1: State, _ s2: State) throws -> Frame
public func encounterFrame(_ s1: StateF32, _ s2: StateF32) throws -> FrameF32
```

### `rtnFrame`

**In plain words:** Gives the three axes that move with one object: one points away from the centre of the planet, one points along the path, and one points at right angles to the orbit plane. Use it to say "ahead", "above" and "to the side" of an object.

```swift
public func rtnFrame(_ s: State) throws -> Frame
public func rtnFrame(_ s: StateF32) throws -> FrameF32
```

### `covRtnToInertial`

**In plain words:** Turns an uncertainty that you know in the RTN axes of an object into the fixed inertial axes. Use it when your uncertainty comes in RTN form and the rest of your data is inertial.

```swift
public func covRtnToInertial(_ s: State, _ c: Cov3) throws -> Cov3
public func covRtnToInertial(_ s: StateF32, _ c: Cov3F32) throws -> Cov3F32
```

### `covInertialToRtn`

**In plain words:** Turns an uncertainty that you know in the fixed inertial axes into the RTN axes of an object. Use it when you want to say how uncertain a position is ahead, above and to the side of the object.

```swift
public func covInertialToRtn(_ s: State, _ c: Cov3) throws -> Cov3
public func covInertialToRtn(_ s: StateF32, _ c: Cov3F32) throws -> Cov3F32
```

### `encounterPlane`

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

```swift
public func encounterPlane(_ s1: State, _ s2: State, _ c1: Cov3, _ c2: Cov3) throws -> Encounter
public func encounterPlane(_ s1: StateF32, _ s2: StateF32, _ c1: Cov3F32, _ c2: Cov3F32) throws -> EncounterF32
```

### `principal2d`

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

```swift
public func principal2d(_ sxx: Double, _ sxy: Double, _ syy: Double) throws -> Principal2
public func principal2d(_ sxx: Float, _ sxy: Float, _ syy: Float) throws -> Principal2F32
```

### `mahalanobis2d`

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

```swift
public func mahalanobis2d(_ e: Encounter) throws -> Double
public func mahalanobis2d(_ e: EncounterF32) throws -> Float
```

### `pcSmallRadius`

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

```swift
public func pcSmallRadius(_ e: Encounter, _ r: Double) throws -> Double
public func pcSmallRadius(_ e: EncounterF32, _ r: Float) throws -> Float
```

### `normalInterval`

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

```swift
public func normalInterval(_ lo: Double, _ hi: Double) throws -> Double
public func normalInterval(_ lo: Float, _ hi: Float) throws -> Float
```

### `normalCentred`

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

```swift
public func normalCentred(_ centre: Double, _ half: Double) throws -> Double
public func normalCentred(_ centre: Float, _ half: Float) throws -> Float
```

### `pcFoster`

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

```swift
public func pcFoster(_ e: Encounter, _ r: Double) throws -> Double
public func pcFoster(_ e: EncounterF32, _ r: Float) throws -> Float
```

### `pcChan`

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

```swift
public func pcChan(_ e: Encounter, _ r: Double) throws -> Double
public func pcChan(_ e: EncounterF32, _ r: Float) throws -> Float
```

### `pcEqualAreaSquare`

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

```swift
public func pcEqualAreaSquare(_ e: Encounter, _ r: Double) throws -> Double
public func pcEqualAreaSquare(_ e: EncounterF32, _ r: Float) throws -> Float
```

### `pcMaxSmallRadius`

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

```swift
public func pcMaxSmallRadius(_ e: Encounter, _ r: Double) throws -> PcMax
public func pcMaxSmallRadius(_ e: EncounterF32, _ r: Float) throws -> PcMaxF32
```

### `apsisGap`

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

```swift
public func apsisGap(_ a1: Double, _ e1: Double, _ a2: Double, _ e2: Double) throws -> Double
public func apsisGap(_ a1: Float, _ e1: Float, _ a2: Float, _ e2: Float) throws -> Float
```

### `encounterDuration`

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

```swift
public func encounterDuration(_ miss: Double, _ speed: Double, _ d: Double) throws -> Double
public func encounterDuration(_ miss: Float, _ speed: Float, _ d: Float) throws -> Float
```

### `pcOrientationBounds`

**In plain words:** Gives the smallest and the largest chance of a hit that you get when the uncertainty turns around. Use it when you do not know the direction of the uncertainty.

```swift
public func pcOrientationBounds(_ e: Encounter, _ r: Double) throws -> Pair
public func pcOrientationBounds(_ e: EncounterF32, _ r: Float) throws -> PairF32
```

### `pcMaxMajorAxis`

**In plain words:** Gives the worst chance of a hit when only the long axis of the uncertainty can change its size. Use it for a careful answer when the long axis is the least certain.

```swift
public func pcMaxMajorAxis(_ e: Encounter, _ r: Double) throws -> PcMax
public func pcMaxMajorAxis(_ e: EncounterF32, _ r: Float) throws -> PcMaxF32
```

### `pcMaxOrientationScale`

**In plain words:** Gives the worst chance of a hit when the uncertainty can turn and can change its size. Use it for the most careful answer.

```swift
public func pcMaxOrientationScale(_ e: Encounter, _ r: Double) throws -> PcMax
public func pcMaxOrientationScale(_ e: EncounterF32, _ r: Float) throws -> PcMaxF32
```

### `pcSmallRadiusScaled`

**In plain words:** Gives the small-radius chance of a hit when you make the uncertainty bigger or smaller by a factor. Use it to see how the chance changes if your uncertainty is wrong.

```swift
public func pcSmallRadiusScaled(_ e: Encounter, _ r: Double, _ k: Double) throws -> Double
public func pcSmallRadiusScaled(_ e: EncounterF32, _ r: Float, _ k: Float) throws -> Float
```

### `pcDilutionScales`

**In plain words:** Gives the two sizes of uncertainty at which the chance of a hit equals a limit that you choose. Use it to see how far a bigger uncertainty can lower the chance of a hit.

```swift
public func pcDilutionScales(_ e: Encounter, _ r: Double, _ threshold: Double) throws -> Pair
public func pcDilutionScales(_ e: EncounterF32, _ r: Float, _ threshold: Float) throws -> PairF32
```

### `normalUpperTail`

**In plain words:** Tells you how much of a bell curve lies above a value. Use it to find the chance of a very large value.

```swift
public func normalUpperTail(_ x: Double) throws -> Double
public func normalUpperTail(_ x: Float) throws -> Float
```

### `normalUpperQuantile`

**In plain words:** Gives the value that has a given part of a bell curve above it. Use it to turn a chance into a distance in standard deviations.

```swift
public func normalUpperQuantile(_ q: Double) throws -> Double
public func normalUpperQuantile(_ q: Float) throws -> Float
```

### `normalQuantile`

**In plain words:** Gives the value that has a given part of a bell curve below it. Use it to turn a chance into a distance in standard deviations.

```swift
public func normalQuantile(_ p: Double) throws -> Double
public func normalQuantile(_ p: Float) throws -> Float
```

### `ellipsoidEntryExit`

**In plain words:** Gives the time when a straight path enters an ellipsoid and the time when it leaves it. Use it when the screening volume is an ellipsoid, not a sphere.

```swift
public func ellipsoidEntryExit(_ dr: Vec3, _ dv: Vec3, _ axes: Vec3) throws -> Pair
public func ellipsoidEntryExit(_ dr: Vec3F32, _ dv: Vec3F32, _ axes: Vec3F32) throws -> PairF32
```

### `ellipsoidDuration`

**In plain words:** Gives how long a straight path stays inside an ellipsoid. Use it to find the length of an encounter with a screening ellipsoid.

```swift
public func ellipsoidDuration(_ dr: Vec3, _ dv: Vec3, _ axes: Vec3) throws -> Double
public func ellipsoidDuration(_ dr: Vec3F32, _ dv: Vec3F32, _ axes: Vec3F32) throws -> Float
```

### `encounterPlaneRtn`

**In plain words:** Does the same work as `encounter_plane`, for uncertainties that you know in the RTN axes of each object. Use it when your covariances come in RTN form.

```swift
public func encounterPlaneRtn(_ s1: State, _ s2: State, _ c1Rtn: Cov3, _ c2Rtn: Cov3) throws -> Encounter
public func encounterPlaneRtn(_ s1: StateF32, _ s2: StateF32, _ c1Rtn: Cov3F32, _ c2Rtn: Cov3F32) throws -> EncounterF32
```

### `relativeStateRtn`

**In plain words:** Gives the position and the velocity of object 2 as seen from object 1, on the RTN axes of object 1. Use it to say where the second object is ahead, above or beside the first.

```swift
public func relativeStateRtn(_ s1: State, _ s2: State) throws -> State
public func relativeStateRtn(_ s1: StateF32, _ s2: StateF32) throws -> StateF32
```

### `missVectorRtn`

**In plain words:** Gives the vector from object 1 to object 2 on the RTN axes of object 1. Use it to see on which side the miss happens.

```swift
public func missVectorRtn(_ s1: State, _ s2: State) throws -> Vec3
public func missVectorRtn(_ s1: StateF32, _ s2: StateF32) throws -> Vec3F32
```

### `mahalanobis3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

```swift
public func mahalanobis3d(_ r1: Vec3, _ r2: Vec3, _ c1: Cov3, _ c2: Cov3) throws -> Double
public func mahalanobis3d(_ r1: Vec3F32, _ r2: Vec3F32, _ c1: Cov3F32, _ c2: Cov3F32) throws -> Float
```

### `mahalanobis3dCombined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

```swift
public func mahalanobis3dCombined(_ r: Vec3, _ c: Cov3) throws -> Double
public func mahalanobis3dCombined(_ r: Vec3F32, _ c: Cov3F32) throws -> Float
```

### `mahalanobis3dTail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

```swift
public func mahalanobis3dTail(_ d: Double) throws -> Double
public func mahalanobis3dTail(_ d: Float) throws -> Float
```


<!-- END FUNCTION SECTIONS -->

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch.

## Release notes

Release 0.1.2 is the first release of the Swift package. It is for Swift 6 on Linux. It is not in a Swift package
index: build it from the source as the Install section says.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
