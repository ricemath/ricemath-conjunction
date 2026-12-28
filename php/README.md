# ricemath-conjunction for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

<!-- php-table:begin -->

| Function | Inputs and units | Result and unit | Other forms |
| --- | --- | --- | --- |
| `closestApproach` | `s1`: State (L, L/t); `s2`: State (L, L/t) | Approach: time, length and speed | `closestApproachF32` (float); `closestApproachPropagate` (standard deviation and note) |
| `encounterFrame` | `s1`: State (L, L/t); `s2`: State (L, L/t) | Frame: dimensionless encounter axes | `encounterFrameF32` (float); `encounterFramePropagate` (standard deviation and note) |
| `rtnFrame` | `s`: State (L, L/t) | Frame: dimensionless RTN axes | `rtnFrameF32` (float); `rtnFramePropagate` (standard deviation and note) |
| `covRtnToInertial` | `s`: State (L, L/t); `c`: Cov3 (L^2) | Cov3: inertial covariance in L^2 | `covRtnToInertialF32` (float); `covRtnToInertialPropagate` (standard deviation and note) |
| `covInertialToRtn` | `s`: State (L, L/t); `c`: Cov3 (L^2) | Cov3: RTN covariance in L^2 | `covInertialToRtnF32` (float); `covInertialToRtnPropagate` (standard deviation and note) |
| `encounterPlane` | `s1`: State (L, L/t); `s2`: State (L, L/t); `c1`: Cov3 (L^2); `c2`: Cov3 (L^2) | Encounter: encounter plane offsets and covariance in L and L^2 | `encounterPlaneF32` (float); `encounterPlanePropagate` (standard deviation and note) |
| `principal2d` | `sxx`: number (L^2); `sxy`: number (L^2); `syy`: number (L^2) | Principal2: principal variances in L^2 and angle in radians | `principal2dF32` (float); `principal2dPropagate` (standard deviation and note) |
| `mahalanobis2d` | `e`: Encounter (L, L^2) | number: squared Mahalanobis distance, dimensionless | `mahalanobis2dF32` (float); `mahalanobis2dPropagate` (standard deviation and note) |
| `pcSmallRadius` | `e`: Encounter (L, L^2); `r`: number (L) | number: small-radius probability, dimensionless | `pcSmallRadiusF32` (float); `pcSmallRadiusPropagate` (standard deviation and note) |
| `normalInterval` | `lo`: number (no unit); `hi`: number (no unit) | number: normal probability of an interval, dimensionless | `normalIntervalF32` (float); `normalIntervalPropagate` (standard deviation and note) |
| `normalCentred` | `centre`: number (no unit); `half`: number (no unit) | number: normal probability of a centred interval, dimensionless | `normalCentredF32` (float); `normalCentredPropagate` (standard deviation and note) |
| `pcFoster` | `e`: Encounter (L, L^2); `r`: number (L) | number: Foster collision probability, dimensionless | `pcFosterF32` (float); `pcFosterPropagate` (standard deviation and note) |
| `pcChan` | `e`: Encounter (L, L^2); `r`: number (L) | number: Chan collision probability, dimensionless | `pcChanF32` (float); `pcChanPropagate` (standard deviation and note) |
| `pcEqualAreaSquare` | `e`: Encounter (L, L^2); `r`: number (L) | number: equal-area square collision probability, dimensionless | `pcEqualAreaSquareF32` (float); `pcEqualAreaSquarePropagate` (standard deviation and note) |
| `pcMaxSmallRadius` | `e`: Encounter (L, L^2); `r`: number (L) | PcMax: maximum probability and scale, dimensionless | `pcMaxSmallRadiusF32` (float); `pcMaxSmallRadiusPropagate` (standard deviation and note) |
| `apsisGap` | `a1`: number (L); `e1`: number (no unit); `a2`: number (L); `e2`: number (no unit) | number: apsis gap in L | `apsisGapF32` (float); `apsisGapPropagate` (standard deviation and note) |
| `encounterDuration` | `miss`: number (L); `speed`: number (L/t); `d`: number (L) | number: encounter duration in t | `encounterDurationF32` (float); `encounterDurationPropagate` (standard deviation and note) |
| `pcOrientationBounds` | `e`: Encounter (L, L^2); `r`: number (L) | Pair: smallest and largest probability over rotations, dimensionless | `pcOrientationBoundsF32` (float); `pcOrientationBoundsPropagate` (standard deviation and note) |
| `pcMaxMajorAxis` | `e`: Encounter (L, L^2); `r`: number (L) | PcMax: maximum probability and scale with the major axis, dimensionless | `pcMaxMajorAxisF32` (float); `pcMaxMajorAxisPropagate` (standard deviation and note) |
| `pcMaxOrientationScale` | `e`: Encounter (L, L^2); `r`: number (L) | PcMax: maximum probability and scale over orientation, dimensionless | `pcMaxOrientationScaleF32` (float); `pcMaxOrientationScalePropagate` (standard deviation and note) |
| `pcSmallRadiusScaled` | `e`: Encounter (L, L^2); `r`: number (L); `k`: number (no unit) | number: scaled small-radius probability, dimensionless | `pcSmallRadiusScaledF32` (float); `pcSmallRadiusScaledPropagate` (standard deviation and note) |
| `pcDilutionScales` | `e`: Encounter (L, L^2); `r`: number (L); `threshold`: number (no unit) | Pair: dilution scales at a probability threshold, dimensionless | `pcDilutionScalesF32` (float); `pcDilutionScalesPropagate` (standard deviation and note) |
| `normalUpperTail` | `x`: number (no unit) | number: normal upper tail probability, dimensionless | `normalUpperTailF32` (float); `normalUpperTailPropagate` (standard deviation and note) |
| `normalUpperQuantile` | `q`: number (no unit) | number: normal upper quantile, dimensionless | `normalUpperQuantileF32` (float); `normalUpperQuantilePropagate` (standard deviation and note) |
| `normalQuantile` | `p`: number (no unit) | number: normal quantile, dimensionless | `normalQuantileF32` (float); `normalQuantilePropagate` (standard deviation and note) |
| `ellipsoidEntryExit` | `dr`: Vec3 (L); `dv`: Vec3 (L/t); `axes`: Vec3 (L) | Pair: entry and exit times in t | `ellipsoidEntryExitF32` (float); `ellipsoidEntryExitPropagate` (standard deviation and note) |
| `ellipsoidDuration` | `dr`: Vec3 (L); `dv`: Vec3 (L/t); `axes`: Vec3 (L) | number: duration inside the ellipsoid in t | `ellipsoidDurationF32` (float); `ellipsoidDurationPropagate` (standard deviation and note) |
| `encounterPlaneRtn` | `s1`: State (L, L/t); `s2`: State (L, L/t); `c1_rtn`: Cov3 (L^2); `c2_rtn`: Cov3 (L^2) | Encounter: encounter plane offsets and covariance from RTN covariances in L and L^2 | `encounterPlaneRtnF32` (float); `encounterPlaneRtnPropagate` (standard deviation and note) |
| `relativeStateRtn` | `s1`: State (L, L/t); `s2`: State (L, L/t) | State: relative state on RTN axes in L and L/t | `relativeStateRtnF32` (float); `relativeStateRtnPropagate` (standard deviation and note) |
| `missVectorRtn` | `s1`: State (L, L/t); `s2`: State (L, L/t) | Vec3: miss vector on RTN axes in L | `missVectorRtnF32` (float); `missVectorRtnPropagate` (standard deviation and note) |
| `mahalanobis3d` | `r1`: Vec3 (L); `r2`: Vec3 (L); `c1`: Cov3 (L^2); `c2`: Cov3 (L^2) | number: distance in standard deviations between two states with covariances, dimensionless | `mahalanobis3dF32` (float) |
| `mahalanobis3dCombined` | `r`: Vec3 (L); `c`: Cov3 (L^2) | number: distance in standard deviations for one miss vector and one combined covariance, dimensionless | `mahalanobis3dCombinedF32` (float) |
| `mahalanobis3dTail` | `d`: number (no unit) | number: chance that a three-dimensional normal error is at least d standard deviations long, dimensionless | `mahalanobis3dTailF32` (float) |
| `pcMonteCarlo` | `relative`: State (L, L/t); `covariance`: list of numbers (L^2); `r`: number (L); `normals`: list of numbers (no unit); `alpha`: number (no unit) | MonteCarlo:  | `pcMonteCarloF32` (float) |
| `pcFosterU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcFosterUF32` (float) |
| `pcFosterF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcFosterF32UF32` (float) |
| `pcChanU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcChanUF32` (float) |
| `pcChanF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcChanF32UF32` (float) |
| `pcSmallRadiusU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcSmallRadiusUF32` (float) |
| `pcSmallRadiusF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcSmallRadiusF32UF32` (float) |
| `principal2dU` | `sxx`: Measured (L^2); `sxy`: Measured (L^2); `syy`: Measured (L^2) | MeasuredPrincipal2Out:  | `principal2dUF32` (float) |
| `principal2dF32U` | `sxx`: Measured (L^2); `sxy`: Measured (L^2); `syy`: Measured (L^2) | MeasuredPrincipal2Out:  | `principal2dF32UF32` (float) |
| `normalIntervalU` | `lo`: Measured (no unit); `hi`: Measured (no unit) | MeasuredOut:  | `normalIntervalUF32` (float) |
| `normalIntervalF32U` | `lo`: Measured (no unit); `hi`: Measured (no unit) | MeasuredOut:  | `normalIntervalF32UF32` (float) |
| `normalCentredU` | `centre`: Measured (no unit); `half`: Measured (no unit) | MeasuredOut:  | `normalCentredUF32` (float) |
| `normalCentredF32U` | `centre`: Measured (no unit); `half`: Measured (no unit) | MeasuredOut:  | `normalCentredF32UF32` (float) |
| `normalUpperTailU` | `x`: Measured (no unit) | MeasuredOut:  | `normalUpperTailUF32` (float) |
| `normalUpperTailF32U` | `x`: Measured (no unit) | MeasuredOut:  | `normalUpperTailF32UF32` (float) |
| `normalUpperQuantileU` | `q`: Measured (no unit) | MeasuredOut:  | `normalUpperQuantileUF32` (float) |
| `normalUpperQuantileF32U` | `q`: Measured (no unit) | MeasuredOut:  | `normalUpperQuantileF32UF32` (float) |
| `normalQuantileU` | `p`: Measured (no unit) | MeasuredOut:  | `normalQuantileUF32` (float) |
| `normalQuantileF32U` | `p`: Measured (no unit) | MeasuredOut:  | `normalQuantileF32UF32` (float) |
| `apsisGapU` | `a1`: Measured (L); `e1`: Measured (no unit); `a2`: Measured (L); `e2`: Measured (no unit) | MeasuredOut:  | `apsisGapUF32` (float) |
| `apsisGapF32U` | `a1`: Measured (L); `e1`: Measured (no unit); `a2`: Measured (L); `e2`: Measured (no unit) | MeasuredOut:  | `apsisGapF32UF32` (float) |
| `encounterDurationU` | `miss`: Measured (L); `speed`: Measured (L/t); `d`: Measured (no unit) | MeasuredOut:  | `encounterDurationUF32` (float) |
| `encounterDurationF32U` | `miss`: Measured (L); `speed`: Measured (L/t); `d`: Measured (no unit) | MeasuredOut:  | `encounterDurationF32UF32` (float) |
| `pcMaxSmallRadiusU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPcMaxOut:  | `pcMaxSmallRadiusUF32` (float) |
| `pcMaxSmallRadiusF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPcMaxOut:  | `pcMaxSmallRadiusF32UF32` (float) |
| `pcMaxMajorAxisU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPcMaxOut:  | `pcMaxMajorAxisUF32` (float) |
| `pcMaxMajorAxisF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPcMaxOut:  | `pcMaxMajorAxisF32UF32` (float) |
| `pcMaxOrientationScaleU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPcMaxOut:  | `pcMaxOrientationScaleUF32` (float) |
| `pcMaxOrientationScaleF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPcMaxOut:  | `pcMaxOrientationScaleF32UF32` (float) |
| `pcOrientationBoundsU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPairOut:  | `pcOrientationBoundsUF32` (float) |
| `pcOrientationBoundsF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredPairOut:  | `pcOrientationBoundsF32UF32` (float) |
| `pcSmallRadiusScaledU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L); `k`: Measured (no unit) | MeasuredOut:  | `pcSmallRadiusScaledUF32` (float) |
| `pcSmallRadiusScaledF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L); `k`: Measured (no unit) | MeasuredOut:  | `pcSmallRadiusScaledF32UF32` (float) |
| `pcDilutionScalesU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L); `threshold`: Measured (no unit) | MeasuredPairOut:  | `pcDilutionScalesUF32` (float) |
| `pcDilutionScalesF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L); `threshold`: Measured (no unit) | MeasuredPairOut:  | `pcDilutionScalesF32UF32` (float) |
| `pcEqualAreaSquareU` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcEqualAreaSquareUF32` (float) |
| `pcEqualAreaSquareF32U` | `e`: MeasuredEncounter (L, L^2); `r`: Measured (L) | MeasuredOut:  | `pcEqualAreaSquareF32UF32` (float) |
| `errorKind` | code | number | none |
| `errorKindName` | code | text | none |
| `version` |  | text | none |
| `noteText` | note | text | none |
| `apsisGapBatch` | see `apsisGap` | not in this package: call the single form in a loop | none |
| `batchKernel` | see `batchKernel` | not in this package: call the single form in a loop | none |
| `encounterDurationBatch` | see `encounterDuration` | not in this package: call the single form in a loop | none |
| `mahalanobis3dBatch` | see `mahalanobis3d` | not in this package: call the single form in a loop | none |

<!-- php-table:end -->

<!-- php-sections:begin -->

### `pcMaxSmallRadius`

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Inputs:** `e`: Encounter (L, L^2); `r`: number (L)

**Result:** PcMax: maximum probability and scale, dimensionless

### `closestApproach`

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Inputs:** `s1`: State (L, L/t); `s2`: State (L, L/t)

**Result:** Approach: time, length and speed

### `encounterFrame`

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Inputs:** `s1`: State (L, L/t); `s2`: State (L, L/t)

**Result:** Frame: dimensionless encounter axes

### `pcChan`

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Inputs:** `e`: Encounter (L, L^2); `r`: number (L)

**Result:** number: Chan collision probability, dimensionless

### `mahalanobis3d`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Inputs:** `r1`: Vec3 (L); `r2`: Vec3 (L); `c1`: Cov3 (L^2); `c2`: Cov3 (L^2)

**Result:** number: distance in standard deviations between two states with covariances, dimensionless

### `mahalanobis3dCombined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Inputs:** `r`: Vec3 (L); `c`: Cov3 (L^2)

**Result:** number: distance in standard deviations for one miss vector and one combined covariance, dimensionless

### `mahalanobis3dTail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Inputs:** `d`: number (no unit)

**Result:** number: chance that a three-dimensional normal error is at least d standard deviations long, dimensionless

### `encounterPlane`

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Inputs:** `s1`: State (L, L/t); `s2`: State (L, L/t); `c1`: Cov3 (L^2); `c2`: Cov3 (L^2)

**Result:** Encounter: encounter plane offsets and covariance in L and L^2

### `pcFoster`

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Inputs:** `e`: Encounter (L, L^2); `r`: number (L)

**Result:** number: Foster collision probability, dimensionless

### `mahalanobis2d`

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Inputs:** `e`: Encounter (L, L^2)

**Result:** number: squared Mahalanobis distance, dimensionless

### `pcSmallRadius`

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Inputs:** `e`: Encounter (L, L^2); `r`: number (L)

**Result:** number: small-radius probability, dimensionless

### `principal2d`

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Inputs:** `sxx`: number (L^2); `sxy`: number (L^2); `syy`: number (L^2)

**Result:** Principal2: principal variances in L^2 and angle in radians

### `normalCentred`

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Inputs:** `centre`: number (no unit); `half`: number (no unit)

**Result:** number: normal probability of a centred interval, dimensionless

### `normalInterval`

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Inputs:** `lo`: number (no unit); `hi`: number (no unit)

**Result:** number: normal probability of an interval, dimensionless

### `apsisGap`

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Inputs:** `a1`: number (L); `e1`: number (no unit); `a2`: number (L); `e2`: number (no unit)

**Result:** number: apsis gap in L

### `encounterDuration`

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Inputs:** `miss`: number (L); `speed`: number (L/t); `d`: number (L)

**Result:** number: encounter duration in t

### `pcEqualAreaSquare`

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Inputs:** `e`: Encounter (L, L^2); `r`: number (L)

**Result:** number: equal-area square collision probability, dimensionless

Not in this language: apsis_gap_batch, batch_kernel, encounter_duration_batch, mahalanobis_3d_batch.

<!-- php-sections:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
