# ricemath-conjunction for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

The ricemath-conjunction library is a set of functions for spacecraft conjunctions. A conjunction is a close pass of two objects in space.
Two objects fly in space. Will they hit each other? This library helps you answer that question.
You give it the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
The library does not calculate orbits. You supply the states and the covariances.
Your COBOL program calls the compiled C library of this project with `CALL`. The folder `cobol/copy` has the copybooks for the records, the status codes and the constants.

## Install

You need GnuCOBOL 3 or later (`cobc`). You also need the compiled C library `libricemath_conjunction_capi` (build it with `cargo build --release -p ricemath-conjunction-capi`).
Copy the folder `cobol/copy` to your project. Compile your program with that folder as the copybook path and link the C library:

```sh
cobc -x -free -I cobol/copy -o myprog myprog.cob -L /path/to/library -lricemath_conjunction_capi
```

Set `LD_LIBRARY_PATH` to the same folder when you run the program.
For a static link, add `-static`. In your code, write `COPY RMSTATUS.` and the copybook of each record you use.

## Quick start

A state is six numbers: `(rx, ry, rz, vx, vy, vz)`. Here the first object is at the origin and moves along x at 1.
The second object is at x = 10, y = 3 and moves along x at -1.
The file `cobol/examples/example.cob` is this program in full. It also shows an error.

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATUS.
       COPY RMERROR.
       COPY RMSTATE REPLACING LEADING ==RM-STATE== BY ==S1==.
       COPY RMSTATE REPLACING LEADING ==RM-STATE== BY ==S2==.
       COPY RMAPPR REPLACING LEADING ==RM-APPROACH== BY ==OUT==.
       01 RC USAGE BINARY-LONG.
       01 SHOWN PIC -9.99.
       PROCEDURE DIVISION.
           MOVE 0 TO S1-R (1) S1-R (2) S1-R (3) S1-V (2) S1-V (3)
           MOVE 1 TO S1-V (1)
           MOVE 10 TO S2-R (1)
           MOVE 3 TO S2-R (2)
           MOVE 0 TO S2-R (3) S2-V (2) S2-V (3)
           MOVE -1 TO S2-V (1)
           CALL "rm_conjunction_closest_approach" USING
               BY REFERENCE S1 S2 OUT RM-ERROR-DETAIL RETURNING RC
           IF RC NOT = RM-CONJUNCTION-OK
               DISPLAY "closest_approach failed"
               STOP RUN
           END-IF
           MOVE OUT-T TO SHOWN
           DISPLAY "time  = " SHOWN
           MOVE OUT-MISS TO SHOWN
           DISPLAY "miss  = " SHOWN
           MOVE OUT-SPEED TO SHOWN
           DISPLAY "speed = " SHOWN
           STOP RUN.
```

Output:

```text
time  =  5.00
miss  =  3.00
speed =  2.00
```

## Errors

A function never stops your program. It returns a status as an integer (`RETURNING RC`) and it fills the record `RM-ERROR-DETAIL` from the copybook `RMERROR`.
When the status is `RM-CONJUNCTION-OK` (0), the call worked. When it is not 0, the call failed.
The status codes are in the copybook `RMSTATUS`: `RM-CONJUNCTION-OK`, `RM-CONJUNCTION-INVALID-INPUT`, `RM-CONJUNCTION-NO-VALUE`, `RM-CONJUNCTION-NO-CONVERGENCE`, `RM-CONJUNCTION-NULL-POINTER`, `RM-CONJUNCTION-PANIC` and `RM-CONJUNCTION-UNKNOWN-ERROR`.
The fields of `RM-ERROR-DETAIL`:

- `RM-ERROR-FIELD`: the name of the input that is wrong. It can be empty. The text ends with a null byte; replace it with a space before you show it.
- `RM-ERROR-REASON`: a short text that tells why, with the same rule.

The call `rm_conjunction_error_kind` (`BY VALUE` status) gives the kind of a status. The call `rm_conjunction_error_kind_name` gives a pointer to the name of the kind, for example `invalid_input`. The call `rm_conjunction_version` gives a pointer to the version text.
The example program `cobol/examples/example.cob` calls `normal_interval` with `lo` 2 and `hi` 1. It shows the status, the kind `invalid_input`, the field `hi` and the reason `must be at least lo`.

## Units and types

Use one unit of length `L` and one unit of time `t`. Speeds are in `L / t`, covariances in `L^2`, angles in radians. Probabilities have no unit.
Numbers are `COMP-2` (double precision). Each function also has a single precision form with the suffix `_f32`, with `COMP-1` numbers and the copybooks that end in `F` (for example `RMSTATEF`).
A scalar input goes `BY VALUE`. A record, and the error record, goes `BY REFERENCE`. The status is `BINARY-LONG`.

- A state `RM-STATE` has `R (1..3)` and `V (1..3)`: `(rx, ry, rz, vx, vy, vz)`.
- A covariance `RM-COV3` has `XX, XY, XZ, YY, YZ, ZZ`.
- An encounter `RM-ENCOUNTER` has `XM, ZM, SXX, SXZ, SZZ`.
- A vector `RM-VEC3` has `X, Y, Z`.
- The output record of each function is given with it.

## Functions

Every function is a C function that you call with `CALL "rm_conjunction_<name>"`. The last two arguments are the output record and `RM-ERROR-DETAIL`.
The text under **Inputs** and **Result** names records such as `State` or `Encounter`; read each one as the record described above.
Every function of the C header can be called from COBOL. No function of the library takes a callback, so no function needs a `PROCEDURE-POINTER`.

### closest_approach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Call:** `CALL "rm_conjunction_closest_approach" USING BY REFERENCE S1 S2 BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is RM-APPROACH.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

### encounter_frame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Call:** `CALL "rm_conjunction_encounter_frame" USING BY REFERENCE S1 S2 BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is RM-FRAME.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

### encounter_plane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Call:** `CALL "rm_conjunction_encounter_plane" USING BY REFERENCE S1 S2 C1 C2 BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is RM-ENCOUNTER.

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

### principal_2d

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Call:** `CALL "rm_conjunction_principal_2d" USING BY VALUE SXX SXY SYY BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is RM-PRINCIPAL2.

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

### mahalanobis_2d

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Call:** `CALL "rm_conjunction_mahalanobis_2d" USING BY REFERENCE E BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

### pc_small_radius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Call:** `CALL "rm_conjunction_pc_small_radius" USING BY REFERENCE E BY VALUE R BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

### pc_foster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Call:** `CALL "rm_conjunction_pc_foster" USING BY REFERENCE E BY VALUE R BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

### pc_chan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Call:** `CALL "rm_conjunction_pc_chan" USING BY REFERENCE E BY VALUE R BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

### pc_equal_area_square

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Call:** `CALL "rm_conjunction_pc_equal_area_square" USING BY REFERENCE E BY VALUE R BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

### pc_max_small_radius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Call:** `CALL "rm_conjunction_pc_max_small_radius" USING BY REFERENCE E BY VALUE R BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is RM-PC-MAX.

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

### normal_interval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Call:** `CALL "rm_conjunction_normal_interval" USING BY VALUE LO HI BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

### normal_centred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Call:** `CALL "rm_conjunction_normal_centred" USING BY VALUE CENTRE HALF BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

### apsis_gap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Call:** `CALL "rm_conjunction_apsis_gap" USING BY VALUE A1 E1 A2 E2 BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

### encounter_duration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Call:** `CALL "rm_conjunction_encounter_duration" USING BY VALUE MISS SPEED D BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`. The output `OUT` is a `COMP-2` number.

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

### mahalanobis_3d

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `CALL "rm_conjunction_mahalanobis_3d" USING BY REFERENCE R1 R2 C1 C2 OUT RM-ERROR-DETAIL RETURNING RC`. `R1` and `R2` are `RM-VEC3`, `C1` and `C2` are `RM-COV3`; `OUT` is a `COMP-2` number.

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1 (xx, xy, xz, yy, yz, zz), in `L^2`. Finite.
- `c2`: Position covariance of object 2, in `L^2`. Finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and two unit covariances it is `5 / sqrt(2)`, about 3.5355339059.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the input), or `c1 + c2` is not positive definite (the error names `c2`), or the result is above the largest value of the type.

**Errors:** `RC` is not 0 on failure. `rm_conjunction_error_kind` gives the kind (invalid input is 1) and `RM-ERROR-DETAIL` names the input. The program `cobol/test/distance3.cob` calls the functions and checks 5 and 0.261464129949111.

### mahalanobis_3d_combined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `CALL "rm_conjunction_mahalanobis_3d_combined" USING BY REFERENCE R C OUT RM-ERROR-DETAIL RETURNING RC`.

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance (xx, xy, xz, yy, yz, zz), in `L^2`. Finite and positive definite.

**Result:** A number without unit: the distance in standard deviations. For `r = (3, 4, 0)` and the unit covariance it is 5.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the error names the input), or the result is above the largest value of the type.

**Errors:** `RC` is not 0 on failure. `rm_conjunction_error_kind` gives the kind (invalid input is 1) and `RM-ERROR-DETAIL` names the input. The program `cobol/test/distance3.cob` calls the functions and checks 5 and 0.261464129949111.

### mahalanobis_3d_tail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `CALL "rm_conjunction_mahalanobis_3d_tail" USING BY VALUE D BY REFERENCE OUT RM-ERROR-DETAIL RETURNING RC`.

**Inputs:**
- `d`: Distance in standard deviations, no unit. Finite and at least 0.

**Result:** A number from 0 to 1 without unit: the chance of a length of at least `d`. It is about 0.2614641299 for `d = 2`. It is not a collision probability.

**It fails when:** `d` is not finite or is less than 0 (the error names `d`).

**Errors:** `RC` is not 0 on failure. `rm_conjunction_error_kind` gives the kind (invalid input is 1) and `RM-ERROR-DETAIL` names the input. The program `cobol/test/distance3.cob` calls the functions and checks 5 and 0.261464129949111.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d, mahalanobis_3d_combined, mahalanobis_3d_batch, mahalanobis_3d_tail

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

The batch functions are in the Rust library only. The `f32` functions are not in this package.

## Measured inputs

You can give a function measured inputs: a value and its standard deviation for each input. The copybook `RMUNC` has one entry ending in `-U` for each of the 18 functions that the C library propagates: `RM-PC-FOSTER-U`, `RM-PC-CHAN-U`, `RM-PC-SMALL-RADIUS-U`, `RM-PC-EQUAL-AREA-SQUARE-U`, `RM-PC-MAX-SMALL-RADIUS-U`, `RM-PC-MAX-MAJOR-AXIS-U`, `RM-PC-MAX-ORIENTATION-SCALE-U`, `RM-PC-ORIENTATION-BOUNDS-U`, `RM-PC-SMALL-RADIUS-SCALED-U`, `RM-PC-DILUTION-SCALES-U`, `RM-PRINCIPAL-2D-U`, `RM-NORMAL-INTERVAL-U`, `RM-NORMAL-CENTRED-U`, `RM-NORMAL-UPPER-TAIL-U`, `RM-NORMAL-UPPER-QUANTILE-U`, `RM-NORMAL-QUANTILE-U`, `RM-APSIS-GAP-U` and `RM-ENCOUNTER-DURATION-U`. Each entry is the name of the C `_propagate` function; `-U-IN` and `-U-OUT` give the number of inputs and outputs. The copybook `RMUNCREC` has the arrays for one call.
A plain call does not change: same arguments, same result bits, same errors. The file `cobol/examples/uncertain.cob` is this section as a program.

Both calls side by side (the arrays are passed by reference; the inputs are in the order of the plain arguments):

```cobol
      *> Plain call.
           CALL "rm_conjunction_normal_quantile" USING
               BY VALUE P BY REFERENCE PROB RM-ERROR-DETAIL RETURNING RC
      *> Measured call: the same inputs, each with a standard deviation.
           MOVE P TO U-VAL (1)
           MOVE 0.0008 TO U-STD (1)
           CALL RM-NORMAL-QUANTILE-U USING
               BY REFERENCE U-VAL (1) U-STD (1)
               BY VALUE NULLP
               BY REFERENCE U-OVAL (1) U-OSTD (1) U-GRAD (1) U-NOTE (1)
                   RM-ERROR-DETAIL
               RETURNING RC
      *> Note access: the kind is the low byte of the note field.
           COMPUTE KIND = FUNCTION MOD (U-NOTE (1), 256)
           CALL "rm_conjunction_note_text" USING
               BY VALUE U-NOTE (1) RETURNING NOTE-PTR
```

Rules of the measured form:

- `NULLP` is a null pointer: the inputs are independent. To link them, pass the address of an `n * n` array in `U-COR`, row by row, with 1 on the diagonal.
- A standard deviation of zero means exact. A negative, infinite or NaN standard deviation gives a status that is not 0, and `RM-ERROR-FIELD` is `std_dev`.
- A nominal value out of range gives the same error as the plain call.
- `U-OVAL` equals the plain result. `U-GRAD` has the derivatives of each output with respect to each input, output by output. `U-OSTD` uses all of them and the correlation.
- Read the note in `U-NOTE`: 0 is a clean output. Kind 1 (`near_limit`) is a valid result whose interval of two standard deviations leaves the range of an input, or that is near a seam; the note field divided by 256 is the position of that input. `rm_conjunction_note_text` returns the text, for example `near_limit: input 1`.
- Near a jump the C library gives no single linear uncertainty for the affected output: kind 2 (`unavailable`), with NaN for value and standard deviation. The other outputs stay usable. When no output is available, the call fails with status `RM-CONJUNCTION-UNAVAILABLE` (7).

## Release notes

Newest first. The full list is in the [changelog](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

- **0.1.1:** the first release of the COBOL binding. It has the copybooks and 30 functions in double precision (`COMP-2`) and in single precision (`COMP-1`).

## Help

If you find a mistake or you have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).
The source of this package is in the [cobol folder](https://github.com/ricemath/ricemath-conjunction/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### pc_monte_carlo

The relative state uses L and L/t; the 36 covariance values are row-major,
ordered rx ry rz vx vy vz, with blocks in L², L²/t and L²/t². The radius
uses L. Normals are supplied by the caller, six dimensionless finite values
per sample. Alpha is a dimensionless failure probability in (0,1). Integer
hits and samples accompany dimensionless pc, lo and hi. Independent normal
draws are required for coverage. No RNG or covariance jitter is used.
InvalidInput names the first invalid argument; NoValue reports unrepresentable
arithmetic. The replay test reads the same draws as Rust and checks all bits.

Call the C symbol with relative, covariance, r, normals, normals_len, alpha, RM-MC and RM-ERROR-DETAIL; use COPY RMMC (f64) or RMMCF (f32).
