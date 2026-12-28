# ricemath-conjunction for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

This library helps you study a close pass of two objects in space.
Give it their positions, velocities and position uncertainties.
It finds the closest pass and the chance of a collision.
You supply the states and covariances. The library does not propagate orbits.

The PHP package calls the C library of this project with the FFI extension of PHP.
It needs PHP 8.2 or later and `ext-ffi`. It has no other package.

## Install

The package is not on a package index. Copy the `php/` folder of the source into your project and build the C library with cargo:

```sh
cargo build --release -p ricemath-conjunction-capi
```

This makes the file `target/release/libricemath_conjunction_capi.so` (the name differs on macOS and Windows).
Tell the package where the file is, in this order:

1. The environment variable `RICEMATH_CONJUNCTION_LIB` names the file.
2. The folder `php/lib/` holds the file.
3. The system library search finds the file.

When no place has the library, the error names each place that the package tried.

Use a Composer path repository to add the package to your project. Put this in the `composer.json` of your project (change `url` to the place of the `php/` folder):

```json
{
    "repositories": [{ "type": "path", "url": "../ricemath-conjunction/php" }],
    "require": { "ricemath/conjunction": "*@dev" }
}
```

Then run `composer update ricemath/conjunction`. Without Composer, use `require 'php/src/autoload.php';` instead.

### The `ffi.enable` setting and a web server

PHP lets only some programs use FFI. The setting `ffi.enable` has three values:

- `preload` (the default): FFI works in command-line programs and in preload scripts. A web request cannot use it, and the package reports an error that names the setting.
- `1` (or `true`): FFI works everywhere. Set this in `php.ini` for a web server.
- `0`: FFI is off.

Run a command-line program like this: `php -d ffi.enable=1 example.php`.
For a web server, set `ffi.enable=1` in `php.ini`. You can add `opcache.preload` with a script that requires `php/src/autoload.php`. This loads the package classes one time when the server starts. It does not replace `ffi.enable=1`: the package still loads the C library in each worker.

## Quick start

This complete program uses kilometres and seconds. Covariances use square kilometres.
Save it as `example.php`.

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Conjunction\Conjunction;
use RiceMath\Conjunction\ConjunctionException;
use RiceMath\Conjunction\Cov3;
use RiceMath\Conjunction\State;

$first = new State([7000.0, 0.0, 0.0], [0.0, 7.5, 0.0]);
$second = new State([7000.1, 0.5, -0.2], [0.0, -7.4, 0.3]);
$covariance = new Cov3(1.0, 0.0, 0.0, 1.0, 0.0, 1.0);
$approach = Conjunction::closestApproach($first, $second);
$plane = Conjunction::encounterPlane($first, $second, $covariance, $covariance);
printf("time: %.6g s\n", $approach->t);
printf("miss: %.6g km\n", $approach->miss);
printf("Pc: %.6g\n", Conjunction::pcFoster($plane, 0.3));
try {
    Conjunction::normalInterval(2.0, 1.0);
} catch (ConjunctionException $error) {
    echo $error->kind->name, ' ', $error->field, "\n";
}
```

Output:

```text
time: 0.0338136 s
miss: 0.214616 km
Pc: 0.0219969
InvalidInput hi
```

## Errors

Each error is one `ConjunctionException`. These fields tell you what went wrong:

- `kind`: an `ErrorKind` value: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError`, `Unavailable` or `LibraryNotFound`.
- `field`: the name of the input that is wrong (for example `hi`), or an empty text.
- `reason`: a sentence that says why.
- `status`: the status code of the C library. `position` is the place of the argument in the C call (one is the first).
- `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`: the numbers of the C error detail. `set` has one bit for each number that is valid.

The package also refuses a list of the wrong length (for example a covariance that is not 36 numbers) before it calls C. That error has the kind `InvalidInput`.

## Number types and memory

The `float` forms (names that end in `F32`) use 32-bit numbers in the C library. A PHP number is always 64-bit, so a result of a `float` form is a PHP `float` that holds a 32-bit value.
The package makes and frees the C memory for each call. You do not free anything.
Result objects are `readonly` classes: `State`, `Cov3`, `Approach`, `Frame`, `Encounter`, `Principal2`, `PcMax`, `Pair`, `Vec3` and `MonteCarlo`. A three-number field (for example `State::$r`) is a list of three `float` values.

## A result with a standard deviation and a note

Each function that has a `Propagate` form takes the inputs as lists: `$value` and `$stdDev` (same units, a standard deviation of zero means exact), and an optional `$correlation` (a square list of lists, `null` means independent inputs). It returns a `Propagated` object:

- `values`: the result of each output.
- `stdDevs`: the standard deviation of each output.
- `notes`: one note number for each output. `0` is clean. `1` (`near_limit`) is a valid result that needs care: its interval of two standard deviations, or a place near it, is near a limit of the formula. `2` means the output has no single standard deviation: the value and the standard deviation are `NAN`.
- `gradient`: the derivative of each output by each input.

Read the text of a note with `$result->noteText()` (or `Conjunction::noteText($note)`).
The `U` form (for example `pcFosterU`) takes one `Measured` (a value and a standard deviation) for each input and returns a `MeasuredOut` (a value, a standard deviation and a note).

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Conjunction\Conjunction;

$result = Conjunction::pcFosterPropagate(
    [2.0, 1.0, 1.0, 0.2, 0.5, 0.3],
    [0.1, 0.1, 0.1, 0.01, 0.01, 0.01],
);
printf("Pc: %.6g\n", $result->values[0]);
printf("standard deviation: %.6g\n", $result->stdDevs[0]);
printf("note: %d\n", $result->notes[0]);
```

Output:

```text
Pc: 0.00617031
standard deviation: 0.00149917
note: 0
```

## Functions

Lengths use one unit `L` that you choose, times use one unit `t`, speeds use `L/t`, covariances use `L^2` and angles are in radians.
Each function is a static method of `RiceMath\Conjunction\Conjunction`. The `float`, `U` and `Propagate` forms of a function share one line.

<!-- php-table:begin -->

| Function | Inputs and units | Result and unit | Other forms |
| --- | --- | --- | --- |
| `closestApproach` | `s1`: State (L, L/t); `s2`: State (L, L/t) | Approach: time, length and speed | `closestApproachF32` (float); `closestApproachPropagate` and `closestApproachPropagateF32` (lists in, standard deviation and note out) |
| `encounterFrame` | `s1`: State (L, L/t); `s2`: State (L, L/t) | Frame: dimensionless encounter axes | `encounterFrameF32` (float); `encounterFramePropagate` and `encounterFramePropagateF32` (lists in, standard deviation and note out) |
| `rtnFrame` | `s`: State (L, L/t) | Frame: dimensionless RTN axes | `rtnFrameF32` (float); `rtnFramePropagate` and `rtnFramePropagateF32` (lists in, standard deviation and note out) |
| `covRtnToInertial` | `s`: State (L, L/t); `c`: Cov3 (L^2) | Cov3: inertial covariance in L^2 | `covRtnToInertialF32` (float); `covRtnToInertialPropagate` and `covRtnToInertialPropagateF32` (lists in, standard deviation and note out) |
| `covInertialToRtn` | `s`: State (L, L/t); `c`: Cov3 (L^2) | Cov3: RTN covariance in L^2 | `covInertialToRtnF32` (float); `covInertialToRtnPropagate` and `covInertialToRtnPropagateF32` (lists in, standard deviation and note out) |
| `encounterPlane` | `s1`: State (L, L/t); `s2`: State (L, L/t); `c1`: Cov3 (L^2); `c2`: Cov3 (L^2) | Encounter: encounter plane offsets and covariance in L and L^2 | `encounterPlaneF32` (float); `encounterPlanePropagate` and `encounterPlanePropagateF32` (lists in, standard deviation and note out) |
| `principal2d` | `sxx`: number (L^2); `sxy`: number (L^2); `syy`: number (L^2) | Principal2: principal variances in L^2 and angle in radians | `principal2dF32` (float); `principal2dU` and `principal2dF32U` (inputs with a standard deviation); `principal2dPropagate` and `principal2dPropagateF32` (lists in, standard deviation and note out) |
| `mahalanobis2d` | `e`: Encounter (L, L^2) | number: squared Mahalanobis distance, dimensionless | `mahalanobis2dF32` (float); `mahalanobis2dPropagate` and `mahalanobis2dPropagateF32` (lists in, standard deviation and note out) |
| `pcSmallRadius` | `e`: Encounter (L, L^2); `r`: number (L) | number: small-radius probability, dimensionless | `pcSmallRadiusF32` (float); `pcSmallRadiusU` and `pcSmallRadiusF32U` (inputs with a standard deviation); `pcSmallRadiusPropagate` and `pcSmallRadiusPropagateF32` (lists in, standard deviation and note out) |
| `normalInterval` | `lo`: number (no unit); `hi`: number (no unit) | number: normal probability of an interval, dimensionless | `normalIntervalF32` (float); `normalIntervalU` and `normalIntervalF32U` (inputs with a standard deviation); `normalIntervalPropagate` and `normalIntervalPropagateF32` (lists in, standard deviation and note out) |
| `normalCentred` | `centre`: number (no unit); `half`: number (no unit) | number: normal probability of a centred interval, dimensionless | `normalCentredF32` (float); `normalCentredU` and `normalCentredF32U` (inputs with a standard deviation); `normalCentredPropagate` and `normalCentredPropagateF32` (lists in, standard deviation and note out) |
| `pcFoster` | `e`: Encounter (L, L^2); `r`: number (L) | number: Foster collision probability, dimensionless | `pcFosterF32` (float); `pcFosterU` and `pcFosterF32U` (inputs with a standard deviation); `pcFosterPropagate` and `pcFosterPropagateF32` (lists in, standard deviation and note out) |
| `pcChan` | `e`: Encounter (L, L^2); `r`: number (L) | number: Chan collision probability, dimensionless | `pcChanF32` (float); `pcChanU` and `pcChanF32U` (inputs with a standard deviation); `pcChanPropagate` and `pcChanPropagateF32` (lists in, standard deviation and note out) |
| `pcEqualAreaSquare` | `e`: Encounter (L, L^2); `r`: number (L) | number: equal-area square collision probability, dimensionless | `pcEqualAreaSquareF32` (float); `pcEqualAreaSquareU` and `pcEqualAreaSquareF32U` (inputs with a standard deviation); `pcEqualAreaSquarePropagate` and `pcEqualAreaSquarePropagateF32` (lists in, standard deviation and note out) |
| `pcMaxSmallRadius` | `e`: Encounter (L, L^2); `r`: number (L) | PcMax: maximum probability and scale, dimensionless | `pcMaxSmallRadiusF32` (float); `pcMaxSmallRadiusU` and `pcMaxSmallRadiusF32U` (inputs with a standard deviation); `pcMaxSmallRadiusPropagate` and `pcMaxSmallRadiusPropagateF32` (lists in, standard deviation and note out) |
| `apsisGap` | `a1`: number (L); `e1`: number (no unit); `a2`: number (L); `e2`: number (no unit) | number: apsis gap in L | `apsisGapF32` (float); `apsisGapU` and `apsisGapF32U` (inputs with a standard deviation); `apsisGapPropagate` and `apsisGapPropagateF32` (lists in, standard deviation and note out) |
| `encounterDuration` | `miss`: number (L); `speed`: number (L/t); `d`: number (L) | number: encounter duration in t | `encounterDurationF32` (float); `encounterDurationU` and `encounterDurationF32U` (inputs with a standard deviation); `encounterDurationPropagate` and `encounterDurationPropagateF32` (lists in, standard deviation and note out) |
| `pcOrientationBounds` | `e`: Encounter (L, L^2); `r`: number (L) | Pair: smallest and largest probability over rotations, dimensionless | `pcOrientationBoundsF32` (float); `pcOrientationBoundsU` and `pcOrientationBoundsF32U` (inputs with a standard deviation); `pcOrientationBoundsPropagate` and `pcOrientationBoundsPropagateF32` (lists in, standard deviation and note out) |
| `pcMaxMajorAxis` | `e`: Encounter (L, L^2); `r`: number (L) | PcMax: maximum probability and scale with the major axis, dimensionless | `pcMaxMajorAxisF32` (float); `pcMaxMajorAxisU` and `pcMaxMajorAxisF32U` (inputs with a standard deviation); `pcMaxMajorAxisPropagate` and `pcMaxMajorAxisPropagateF32` (lists in, standard deviation and note out) |
| `pcMaxOrientationScale` | `e`: Encounter (L, L^2); `r`: number (L) | PcMax: maximum probability and scale over orientation, dimensionless | `pcMaxOrientationScaleF32` (float); `pcMaxOrientationScaleU` and `pcMaxOrientationScaleF32U` (inputs with a standard deviation); `pcMaxOrientationScalePropagate` and `pcMaxOrientationScalePropagateF32` (lists in, standard deviation and note out) |
| `pcSmallRadiusScaled` | `e`: Encounter (L, L^2); `r`: number (L); `k`: number (no unit) | number: scaled small-radius probability, dimensionless | `pcSmallRadiusScaledF32` (float); `pcSmallRadiusScaledU` and `pcSmallRadiusScaledF32U` (inputs with a standard deviation); `pcSmallRadiusScaledPropagate` and `pcSmallRadiusScaledPropagateF32` (lists in, standard deviation and note out) |
| `pcDilutionScales` | `e`: Encounter (L, L^2); `r`: number (L); `threshold`: number (no unit) | Pair: dilution scales at a probability threshold, dimensionless | `pcDilutionScalesF32` (float); `pcDilutionScalesU` and `pcDilutionScalesF32U` (inputs with a standard deviation); `pcDilutionScalesPropagate` and `pcDilutionScalesPropagateF32` (lists in, standard deviation and note out) |
| `normalUpperTail` | `x`: number (no unit) | number: normal upper tail probability, dimensionless | `normalUpperTailF32` (float); `normalUpperTailU` and `normalUpperTailF32U` (inputs with a standard deviation); `normalUpperTailPropagate` and `normalUpperTailPropagateF32` (lists in, standard deviation and note out) |
| `normalUpperQuantile` | `q`: number (no unit) | number: normal upper quantile, dimensionless | `normalUpperQuantileF32` (float); `normalUpperQuantileU` and `normalUpperQuantileF32U` (inputs with a standard deviation); `normalUpperQuantilePropagate` and `normalUpperQuantilePropagateF32` (lists in, standard deviation and note out) |
| `normalQuantile` | `p`: number (no unit) | number: normal quantile, dimensionless | `normalQuantileF32` (float); `normalQuantileU` and `normalQuantileF32U` (inputs with a standard deviation); `normalQuantilePropagate` and `normalQuantilePropagateF32` (lists in, standard deviation and note out) |
| `ellipsoidEntryExit` | `dr`: Vec3 (L); `dv`: Vec3 (L/t); `axes`: Vec3 (L) | Pair: entry and exit times in t | `ellipsoidEntryExitF32` (float); `ellipsoidEntryExitPropagate` and `ellipsoidEntryExitPropagateF32` (lists in, standard deviation and note out) |
| `ellipsoidDuration` | `dr`: Vec3 (L); `dv`: Vec3 (L/t); `axes`: Vec3 (L) | number: duration inside the ellipsoid in t | `ellipsoidDurationF32` (float); `ellipsoidDurationPropagate` and `ellipsoidDurationPropagateF32` (lists in, standard deviation and note out) |
| `encounterPlaneRtn` | `s1`: State (L, L/t); `s2`: State (L, L/t); `c1_rtn`: Cov3 (L^2); `c2_rtn`: Cov3 (L^2) | Encounter: encounter plane offsets and covariance from RTN covariances in L and L^2 | `encounterPlaneRtnF32` (float); `encounterPlaneRtnPropagate` and `encounterPlaneRtnPropagateF32` (lists in, standard deviation and note out) |
| `relativeStateRtn` | `s1`: State (L, L/t); `s2`: State (L, L/t) | State: relative state on RTN axes in L and L/t | `relativeStateRtnF32` (float); `relativeStateRtnPropagate` and `relativeStateRtnPropagateF32` (lists in, standard deviation and note out) |
| `missVectorRtn` | `s1`: State (L, L/t); `s2`: State (L, L/t) | Vec3: miss vector on RTN axes in L | `missVectorRtnF32` (float); `missVectorRtnPropagate` and `missVectorRtnPropagateF32` (lists in, standard deviation and note out) |
| `mahalanobis3d` | `r1`: Vec3 (L); `r2`: Vec3 (L); `c1`: Cov3 (L^2); `c2`: Cov3 (L^2) | number: distance in standard deviations between two states with covariances, dimensionless | `mahalanobis3dF32` (float) |
| `mahalanobis3dCombined` | `r`: Vec3 (L); `c`: Cov3 (L^2) | number: distance in standard deviations for one miss vector and one combined covariance, dimensionless | `mahalanobis3dCombinedF32` (float) |
| `mahalanobis3dTail` | `d`: number (no unit) | number: chance that a three-dimensional normal error is at least d standard deviations long, dimensionless | `mahalanobis3dTailF32` (float) |
| `pcMonteCarlo` | `relative`: State (L, L/t); `covariance`: list of numbers (L^2); `r`: number (L); `normals`: list of numbers (no unit); `alpha`: number (no unit) | MonteCarlo:  | `pcMonteCarloF32` (float) |
| `errorKind` | code | number | none |
| `errorKindName` | code | text | none |
| `version` |  | text | none |
| `noteText` | note | text | none |
| `apsisGapBatch` | the inputs of the single form | not in this package: call the single form in a loop | none |
| `batchKernel` | the inputs of the single form | not in this package: call the single form in a loop | none |
| `encounterDurationBatch` | the inputs of the single form | not in this package: call the single form in a loop | none |
| `mahalanobis3dBatch` | the inputs of the single form | not in this package: call the single form in a loop | none |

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

## C coverage

Every function of the C library has a PHP method. No C function is left out.
The Rust batch helpers are not in the C library, so they are not in this package. Use a PHP loop for batch calculations.

## Release notes

This is the first version of the PHP package. It has one static method for each function of the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
