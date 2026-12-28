# ricemath-conjunction for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

This library helps you study a close pass of two objects in space.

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
| `apsisGapPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `apsisGapUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `closestApproachPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `covInertialToRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `covRtnToInertialPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `ellipsoidDurationPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `ellipsoidEntryExitPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterDurationF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `encounterDurationPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterDurationUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `encounterFramePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterPlanePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `encounterPlaneRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `mahalanobis2dPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `missVectorRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalCentredF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalCentredPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalCentredUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalIntervalF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalIntervalPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalIntervalUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalQuantileF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalQuantilePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalQuantileUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperQuantileF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperQuantilePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalUpperQuantileUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperTailF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `normalUpperTailPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `normalUpperTailUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `noteText` | none | No Kotlin call: the Java package has no public method that calls this function. |
| `pcChanF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcChanPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcChanUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcDilutionScalesF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcDilutionScalesPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcDilutionScalesUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcEqualAreaSquareF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcEqualAreaSquarePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcEqualAreaSquareUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcFosterF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcFosterPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcFosterUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxMajorAxisF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxMajorAxisPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcMaxMajorAxisUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxOrientationScaleF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxOrientationScalePropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcMaxOrientationScaleUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxSmallRadiusF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcMaxSmallRadiusPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcMaxSmallRadiusUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcOrientationBoundsF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcOrientationBoundsPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcOrientationBoundsUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcSmallRadiusScaledF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusScaledPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `pcSmallRadiusScaledUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `pcSmallRadiusUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `principal2dF32UU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `principal2dPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `principal2dUU` | none | No Kotlin call: the Java package calls the propagate form, not this native uncertain form. |
| `relativeStateRtnPropagate` | none | No Kotlin call: the Java package has no array form of this function. |
| `rtnFramePropagate` | none | No Kotlin call: the Java package has no array form of this function. |

<!-- END FUNCTION TABLE -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
