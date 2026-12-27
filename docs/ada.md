# conjunction, for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

The conjunction library finds how close two objects in space pass each other. It also gives the chance that they hit. The Ada package `Ricemath_Conjunction` is a native Ada 2022 port of the Rust crate. It needs no other library.
See the [Rust guide](guide/index.md) for methods and input requirements.

## Install

The crate is not in the Alire index yet, so `alr with ricemath_conjunction` alone does not work. Copy this repository, then add the crate from the copy:

```sh
git clone https://github.com/ricemath/ricemath-conjunction.git
alr with ricemath_conjunction --use=<path of the copy>/ada
```

Or, from a clone, add the project file to your own project file:

```ada
with "ricemath_conjunction/ada/ricemath_conjunction.gpr";
```

Use GNAT with Ada 2022 (`-gnat2022`).

## Number types

Every package is generic over a floating point type. First make the types package, then make each package that you need. This code uses `Long_Float`:

```ada
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Gauss2;

package Ty is new Ricemath_Conjunction.Types (Long_Float);
package Ap is new Ricemath_Conjunction.Approach (Long_Float, Ty);
package Ga is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty);
```

`Float` works the same way. These types are in `Ty`:

- `State` has `R` and `V`, each `Vector3`. `Cov3` has `XX`, `XY`, `XZ`, `YY`, `YZ`, `ZZ`. `Encounter` has `XM`, `ZM`, `SXX`, `SXZ`, `SZZ`.
- `Approach` has `T`, `Miss`, `Speed`. `Frame` has `X`, `Y`, `Z`. `Principal2` has `Var_Major`, `Var_Minor`, `Angle`. `Pc_Max` has `Pc`, `K`.
- A record does no check when you fill it. The function checks the numbers when you call it.

Package instances that this page uses:

```ada

package Ap is new Ricemath_Conjunction.Approach (Real, Ty);
package En is new Ricemath_Conjunction.Encounter (Real, Ty, Ap);
package Ga is new Ricemath_Conjunction.Gauss2 (Real, Ty);
package Ch is new Ricemath_Conjunction.Chan (Real, Ty);
package Fo is new Ricemath_Conjunction.Foster (Real, Ty, Ga, No);
package Sq is new Ricemath_Conjunction.Square (Real, Ty, Ga, No);
package Al is new Ricemath_Conjunction.Alfano (Real, Ty, Ga);
package No is new Ricemath_Conjunction.Normal (Real);
package Sc is new Ricemath_Conjunction.Screen (Real, Ty, No);
```

## Errors

An error is a value, not an exception. Each function returns a record `Result` with the field `Ok`. When `Ok` is `True`, read `Value`. When `Ok` is `False`, read `Err`. `Error_Text (Err)` gives a text. There are three kinds of error in `Err.Kind`:

| Kind | What it means | What to do |
|---|---|---|
| `Invalid_Input` | An input is wrong. `Err.Name` names it. | Correct the input. |
| `No_Value` | The inputs are valid, but the answer is not a finite number. | Check the geometry. For example, the two velocities must not be equal. |
| `No_Convergence` | An iteration did not finish. | Change the input a little, or use another method. |

## Example program

The program in `ada/examples/` uses the main functions and has one error case. The code is `example_report.adb`. `example_main.adb` prints its text. Build it with `gprbuild -P ada/examples/examples.gpr`.

```ada
with Ricemath_Conjunction;
with Ricemath_Conjunction.Approach;
with Ricemath_Conjunction.Encounter;
with Ricemath_Conjunction.Gauss2;

package body Example_Report is

   package Ty is new Ricemath_Conjunction.Types (Long_Float);
   package Ap is new Ricemath_Conjunction.Approach (Long_Float, Ty);
   package En is new Ricemath_Conjunction.Encounter (Long_Float, Ty, Ap);
   package Ga is new Ricemath_Conjunction.Gauss2 (Long_Float, Ty);

   function Text return String is
      LF : constant Character := ASCII.LF;
      --  Two states in km and km/s. The velocities differ.
      S1   : constant Ty.State := (R => [0.0, 0.0, 0.0], V => [0.0, 0.0, 0.0]);
      S2   : constant Ty.State := (R => [3.0, 4.0, 0.0], V => [-1.0, 0.0, 0.0]);
      Same : constant Ty.State := (R => [3.0, 4.0, 0.0], V => [0.0, 0.0, 0.0]);
      C    : constant Ty.Cov3 := (1.0, 0.0, 0.0, 1.0, 0.0, 1.0);
      E    : constant Ty.Encounter := (4.0, 0.0, 4.0, 0.0, 1.0);
      Result : String (1 .. 1000);
      Last   : Natural := 0;

      procedure Add (S : String) is
      begin
         Result (Last + 1 .. Last + S'Length) := S;
         Last := Last + S'Length;
      end Add;

      Appr  : constant Ap.Approach_Result := Ap.Closest_Approach (S1, S2);
      Plane : constant Ap.Encounter_Result := En.Encounter_Plane (S1, S2, C, C);
      Axes  : constant Ga.Principal_Result := Ga.Principal_2D (4.0, 0.0, 1.0);
      Dist  : constant Ga.Real_Result := Ga.Mahalanobis_2D (E);
      Bad   : constant Ap.Approach_Result := Ap.Closest_Approach (S1, Same);
   begin
      if Appr.Ok then
         Add ("t s:" & Long_Float'Image (Appr.Value.T) & LF);
         Add ("miss km:" & Long_Float'Image (Appr.Value.Miss) & LF);
      end if;
      if Plane.Ok then
         Add ("plane sxx km2:" & Long_Float'Image (Plane.Value.SXX) & LF);
      end if;
      if Axes.Ok then
         Add ("major variance:" & Long_Float'Image (Axes.Value.Var_Major) & LF);
      end if;
      if Dist.Ok then
         Add ("mahalanobis:" & Long_Float'Image (Dist.Value) & LF);
      end if;
      if not Bad.Ok then
         Add ("error: " & Ricemath_Conjunction.Error_Text (Bad.Err) & LF);
      end if;
      return Result (1 .. Last);
   end Text;

end Example_Report;
```

It prints:

```text
t s: 3.00000000000000E+00
miss km: 4.00000000000000E+00
plane sxx km2: 2.00000000000000E+00
major variance: 4.00000000000000E+00
mahalanobis: 2.00000000000000E+00
error: no value: the relative velocity is zero
```

The tests compare this code and this output with the files. A changed line in this page fails the test and names the line.

## Measured inputs

Each function of the packages `Normal_Measured`, `Screen_Measured`, `Chan_Measured`, `Disk_Measured` and `Plane_Measured` has a second call with the same name. It takes one `Measured` value (a value and a standard deviation) for each input, in the plain order. Plain calls do not change: the same names, types, error messages and result bits as before.

Both calls side by side:

```ada
Plain : constant No.Real_Result := No.Normal_Interval (-1.0, 2.0);
Meas  : constant Un.Result :=
  Nm.Normal_Interval (Un.Measure (-1.0, 0.1), Un.Measure (2.0, 0.1));
--  Plain.Value and Meas.Value have the same bits.
--  Un.Image (Meas) is, for example, "value +/- deviation".
```

Read the result with `Un.Value (Meas)`, `Un.Std_Dev (Meas)`, `Meas.Gradient (I)` and `Meas.Note`. `Un.Image` gives the text of the note, for example `near_limit: q` when the interval of two standard deviations of input `q` leaves its range, or `near_limit: miss` when a seam lies within two standard deviations. A value with a standard deviation of 0 is exact (`Un.Exact`). A negative or not finite standard deviation gives an `Invalid_Input` error that names `std_dev`. Add a correlation matrix as the last argument; the default is the identity. If an output is not available, `Un.Image` gives the reason and `Un.Value` raises `Unavailable_Error`.

This release covers `Normal_Interval`, `Normal_Centred`, `Normal_Upper_Tail`, `Normal_Upper_Quantile`, `Normal_Quantile`, `Apsis_Gap`, `Encounter_Duration`, `Pc_Chan`, `Pc_Small_Radius`, `Pc_Foster`, `Pc_Equal_Area_Square`, `Principal_2D`, and the 18 functions of the package `Geometry_Measured` (see below).

### Geometry and Alfano functions

The package `Geometry_Measured` has the measured form of 18 functions with several outputs: `Closest_Approach`, `Encounter_Frame`, `Rtn_Frame`, `Cov_Rtn_To_Inertial`, `Cov_Inertial_To_Rtn`, `Encounter_Plane_Rtn`, `Encounter_Plane`, `Relative_State_Rtn`, `Miss_Vector_Rtn`, `Mahalanobis_2D`, `Ellipsoid_Entry_Exit`, `Ellipsoid_Duration`, `Pc_Max_Small_Radius`, `Pc_Max_Major_Axis`, `Pc_Max_Orientation_Scale`, `Pc_Orientation_Bounds`, `Pc_Small_Radius_Scaled` and `Pc_Dilution_Scales`.

Each function takes one `Measured_Array` with all inputs, in the order of the plain function. A state is `rx ry rz vx vy vz`. A covariance is `xx xy xz yy yz zz`. The Alfano functions take `xm zm sxx sxz szz r`, then `k` or the threshold. A wrong number of inputs gives an `Invalid_Input` error that names `values`. A correlation matrix is an optional last argument.

The result is a `Multi_Result`. It has `Value`, `Std_Dev`, `Jacobian` and `Covariance` for the outputs `1 .. Outs`, and a `Note`. The slopes are five-point central differences of the plain function, and the deviations are first order. A zero miss in a frame function gives an unavailable result. `Pc_Max_Small_Radius`, `Pc_Max_Major_Axis` and `Pc_Max_Orientation_Scale` give `pc` and `k` as outputs 1 and 2. `Pc_Orientation_Bounds` and `Pc_Dilution_Scales` give the low and the high value.

```ada
Frame : constant Gm.Multi_Result :=
  Gm.Rtn_Frame
    ([Un.Measure (7000.0, 0.1), Un.Exact (0.0), Un.Exact (0.0),
      Un.Exact (0.0), Un.Measure (7.5, 0.001), Un.Exact (0.0)]);
```

`Pc_Foster` with a plain call and with a standard deviation on the radius (a correlation matrix is an optional last argument):

```ada
Plain : constant No.Real_Result :=
  Fo.Pc_Foster ((XM => 1.0, ZM => 0.5, SXX => 4.0, SXZ => 0.5, SZZ => 2.0), 1.5);
Meas  : constant Un.Result :=
  Dm.Pc_Foster
    (Un.Exact (1.0), Un.Exact (0.5), Un.Exact (4.0), Un.Exact (0.5),
     Un.Exact (2.0), Un.Measure (1.5, 0.01));
--  Plain.Value and Meas.Value have the same bits; Meas.Std_Dev is the deviation.
```

`Principal_2D` takes three `Measured` values and returns a `Principal_Out` with the results `Var_Major`, `Var_Minor` and `Angle`. The angle is unavailable within two standard deviations of the point `sxx = syy`, `sxy = 0`.

## Functions

Each section gives the call, the input types, the units and limits, the result, the errors and an example. A length is in `L`, a time in `t`. A covariance is in `L^2`. A probability has no unit.

### `Closest_Approach`

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

**Call:** `Ap.Closest_Approach (S1, S2 : Ty.State) return Ap.Approach_Result`

**Inputs:** 
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

**Units, limits and errors in Ada:** t = -dot(dr, dv/|dv|)/|dv|; miss = |dr cross (dv/|dv|)|. Results use t, L, L/t. Invalid_Input checks s1 then s2 for finiteness. No_Value: zero relative speed or nonfinite result.

**Example:**

```ada
Result : constant Ap.Approach_Result :=
  Ap.Closest_Approach (S1, S2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Encounter_Frame`

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

**Call:** `Ap.Encounter_Frame (S1, S2 : Ty.State) return Ap.Frame_Result`

**Inputs:** 
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

**Units, limits and errors in Ada:** y = unit(dv), z = unit(dr cross y), x = y cross z (unitless). At zero miss, x projects the first least aligned Cartesian axis. Errors: as Closest_Approach; nonfinite cross product gives No_Value.

**Example:**

```ada
Result : constant Ap.Frame_Result :=
  Ap.Encounter_Frame (S1, S2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Rtn_Frame`

**In plain words:** x = unit(r), z = unit(r cross v), y = z cross x (unitless).

**Call:** `Ap.Rtn_Frame (S : Ty.State) return Ap.Frame_Result`

**Units, limits and errors in Ada:** x = unit(r), z = unit(r cross v), y = z cross x (unitless). Scale inputs before crossing. Invalid_Input names s for nonfinite input. No_Value: zero position, zero angular momentum, or nonfinite result.

**Example:**

```ada
Result : constant Ap.Frame_Result :=
  Ap.Rtn_Frame (S);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Cov_Rtn_To_Inertial`

**In plain words:** F^T C F in L^2, with F the RTN rows.

**Call:** `Ap.Cov_Rtn_To_Inertial (S : Ty.State; C : Ty.Cov3) return Ap.Cov_Result`

**Units, limits and errors in Ada:** F^T C F in L^2, with F the RTN rows. Invalid_Input checks s then c (finite entries, nonnegative variances). No_Value: undefined axes or overflow.

**Example:**

```ada
Result : constant Ap.Cov_Result :=
  Ap.Cov_Rtn_To_Inertial (S, C);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Cov_Inertial_To_Rtn`

**In plain words:** F C F^T in L^2.

**Call:** `Ap.Cov_Inertial_To_Rtn (S : Ty.State; C : Ty.Cov3) return Ap.Cov_Result`

**Units, limits and errors in Ada:** F C F^T in L^2. Errors: same as Cov_Rtn_To_Inertial.

**Example:**

```ada
Result : constant Ap.Cov_Result :=
  Ap.Cov_Inertial_To_Rtn (S, C);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Encounter_Plane_Rtn`

**In plain words:** Rotate each covariance by its own RTN frame, then project onto the encounter plane.

**Call:** `Ap.Encounter_Plane_Rtn (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Ap.Encounter_Result`

**Units, limits and errors in Ada:** Rotate each covariance by its own RTN frame, then project onto the encounter plane. Miss uses L, covariance L^2. Invalid_Input checks s1 then s2, then rotations (c) and projection (c1, c2). No_Value: undefined frames, equal velocities, nonfinite results.

**Example:**

```ada
Result : constant Ap.Encounter_Result :=
  Ap.Encounter_Plane_Rtn (S1, S2, C1, C2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Relative_State_Rtn`

**In plain words:** F1 dr and F1 dv in L and L/t, without rotating-frame correction.

**Call:** `Ap.Relative_State_Rtn (S1, S2 : Ty.State) return Ap.State_Result`

**Units, limits and errors in Ada:** F1 dr and F1 dv in L and L/t, without rotating-frame correction. Invalid_Input checks s1 then s2; No_Value: undefined axes/overflow.

**Example:**

```ada
Result : constant Ap.State_Result :=
  Ap.Relative_State_Rtn (S1, S2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Miss_Vector_Rtn`

**In plain words:** F1 (dr + t dv) at closest approach, in L.

**Call:** `Ap.Miss_Vector_Rtn (S1, S2 : Ty.State) return Ap.Vector_Result`

**Units, limits and errors in Ada:** F1 (dr + t dv) at closest approach, in L. Errors: Relative_State_Rtn and Closest_Approach, in that order.

**Example:**

```ada
Result : constant Ap.Vector_Result :=
  Ap.Miss_Vector_Rtn (S1, S2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Project_Plane`

**In plain words:** Shared projection for the Encounter package: xm = miss, zm = 0; sxx, sxz, szz = a^T C1 b + a^T C2 b, with nine ordered products.

**Call:** `Ap.Project_Plane (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Ap.Encounter_Result`

**Units, limits and errors in Ada:** Shared projection for the Encounter package: xm = miss, zm = 0; sxx, sxz, szz = a^T C1 b + a^T C2 b, with nine ordered products. Units: L and L^2. Invalid_Input checks s1, s2, c1, c2 (finite, nonnegative diagonals and 2x2 minors); No_Value: geometry/overflow.

**Example:**

```ada
Result : constant Ap.Encounter_Result :=
  Ap.Project_Plane (S1, S2, C1, C2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Norm`

**In plain words:** Scaled Euclidean norm, in the input unit.

**Call:** `Ap.Norm (V : Ty.Vector3) return Real`

**Units, limits and errors in Ada:** Scaled Euclidean norm, in the input unit. Nonfinite inputs propagate.

**Example:**

```ada
Result : constant Real :=
  Ap.Norm (V);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Encounter_Plane`

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

**Call:** `En.Encounter_Plane (S1, S2 : Ty.State; C1, C2 : Ty.Cov3) return Ap.Encounter_Result`

**Inputs:** 
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

**Units, limits and errors in Ada:** xm = miss (L), zm = 0 (L); covariance = a^T C1 b + a^T C2 b (L^2). Invalid_Input checks s1, s2, c1, c2 in order. Covariances need finite entries, nonnegative diagonals and nonnegative 2x2 principal minors. No_Value: equal velocities or nonfinite geometry/projection.

**Example:**

```ada
Result : constant Ap.Encounter_Result :=
  En.Encounter_Plane (S1, S2, C1, C2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Principal_2D`

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

**Call:** `Ga.Principal_2D (Sxx, Sxy, Syy : Real) return Ga.Principal_Result`

**Inputs:** 
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

**Units, limits and errors in Ada:** Eigenvalues and angle of [[Sxx, Sxy], [Sxy, Syy]]. h = sxx/2 - syy/2, d = hypot (h, sxy) var_major = sxx/2 + syy/2 + d var_minor = (sxx syy - sxy sxy) / var_major (0 when var_major = 0) angle = atan2 (sxy, h) / 2; sxy = 0: 0 when sxx >= syy, else pi/2 Units: variances in L^2; the angle in radians in (-pi/2, pi/2]. Errors: Invalid_Input "sxx" or "syy" (not finite or below 0), "sxy" (not finite, or not positive semidefinite); No_Value on overflow.

**Example:**

```ada
Result : constant Ga.Principal_Result :=
  Ga.Principal_2D (Sxx, Sxy, Syy);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Mahalanobis_2D`

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

**Call:** `Ga.Mahalanobis_2D (E : Ty.Encounter) return Ga.Real_Result`

**Inputs:** 
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

**Units, limits and errors in Ada:** d = hypot (xm / sqrt (sxx), (zm - sxz (xm / sxx)) / sqrt (det / sxx)), det = sxx szz - sxz sxz. The result has no unit (standard deviations). Errors: Invalid_Input for xm, zm, sxx, sxz, szz in this order (the variances must be above 0), then "sxz" when det is not above 0; No_Value when the result is not finite.

**Example:**

```ada
Result : constant Ga.Real_Result :=
  Ga.Mahalanobis_2D (E);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Mahalanobis_3D`

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

**Call:** `D3.Mahalanobis_3D (R1, R2 : Ty.Vector3; C1, C2 : Ty.Cov3) return D3.Real_Result`

**Inputs:** 
- `r1`, `r2`: positions in `L`, all parts finite.
- `c1`, `c2`: position covariances in `L^2`, all parts finite. `c1 + c2` must be positive definite.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the argument, in this order), or `c1 + c2` is not positive definite (the name is `c2`), or the result is above the largest value (`No_Value`).

**Units, limits and errors in Ada:** d = sqrt (r^T C^-1 r), r = r2 - r1, C = c1 + c2, by a Cholesky factor and a forward solve; no inverse. `D3` is `Ricemath_Conjunction.Distance3 (Real, Ty)`.

**Example:**

```ada
Result : constant D3.Real_Result :=
  D3.Mahalanobis_3D (R1, R2, C1, C2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Mahalanobis_3D_Combined`

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

**Call:** `D3.Mahalanobis_3D_Combined (R : Ty.Vector3; C : Ty.Cov3) return D3.Real_Result`

**Inputs:** 
- `r`: the relative position in `L`, all parts finite.
- `c`: the combined covariance in `L^2`, all parts finite and positive definite.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the name is `r` or `c`), or the result is above the largest value (`No_Value`).

**Units, limits and errors in Ada:** d = sqrt (r^T C^-1 r). It is `Mahalanobis_3D` for one combined covariance.

**Example:**

```ada
Result : constant D3.Real_Result :=
  D3.Mahalanobis_3D_Combined (R, C);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Mahalanobis_3D_Batch`

**In plain words:** Computes the three-dimensional distance in standard deviations for many pairs in one call. Use it to screen a catalogue.

**Call:** `D3.Mahalanobis_3D_Batch (R1, R2 : D3.Vector3_Array; C1, C2 : D3.Cov3_Array; Output : in out D3.Result_Array) return D3.Batch_Status`

**Inputs:** 
- `r1`, `r2`: positions, one per pair, with the first index 1.
- `c1`, `c2`: covariances, one per pair, with the first index 1.
- `output`: one `Real_Result` per pair; the function writes it.

**Result:** A `Batch_Status`. With `Ok` the lane `I` of `Output` holds the result of `Mahalanobis_3D` for the pair `I`.

**It fails when:** a slice has another length than `r1`: `Ok` is False, `Argument` names the first such slice (`r2`, `c1`, `c2`, `out`), and nothing is written. A lane has its own error in `Output`.

**Units, limits and errors in Ada:** Lane by lane, with no SIMD and no allocation: the caller gives `Output`.

**Example:**

```ada
Status : constant D3.Batch_Status :=
  D3.Mahalanobis_3D_Batch (R1, R2, C1, C2, Output);
--  Test Status.Ok. Read Output (I) for each lane.
```

### `Mahalanobis_3D_Tail`

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

**Call:** `D3.Mahalanobis_3D_Tail (D : Real) return D3.Real_Result`

**Inputs:** 
- `d`: the distance, no unit, finite and at least 0.

**Result:** A number from 0 to 1.

**It fails when:** `d` is not finite or is less than 0 (the name is `d`).

**Units, limits and errors in Ada:** erfc (d / sqrt 2) + sqrt (2 / pi) d exp (-d^2 / 2); the value at d = 2 is 0.261464129949111.

**Example:**

```ada
Result : constant D3.Real_Result :=
  D3.Mahalanobis_3D_Tail (2.0);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Small_Radius`

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

**Call:** `Ga.Pc_Small_Radius (E : Ty.Encounter; R : Real) return Ga.Real_Result`

**Inputs:** 
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

**Units, limits and errors in Ada:** r^2 / (2 sqrt (det)) exp (-d^2 / 2), no unit; it can exceed 1. Errors: those of Mahalanobis_2D, then "r" (not finite or not above 0); No_Value when the result is not finite.

**Example:**

```ada
Result : constant Ga.Real_Result :=
  Ga.Pc_Small_Radius (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Chan`

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

**Call:** `Ch.Pc_Chan (E : Ty.Encounter; R : Real) return Ch.Real_Result`

**Inputs:** 
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

**Units, limits and errors in Ada:** P = sum over m >= 0 of w_m G_m, w_m = exp (-x) x^m / m!, G_m = P (m + 1, y), x = d^2 / 2, y = r^2 / (2 sqrt (det)), d the Mahalanobis distance, det = sxx szz - sxz sxz. x = 0: P = -expm1 (-y). The result is min (P, 1), with no unit. Units: xm, zm and r in L; the covariance in L^2. Errors: Invalid_Input for xm, zm, sxx, sxz, szz in this order, "sxz" when det is not above 0, then "r" (not finite or not above 0); No_Value when a value is not finite; No_Convergence when the gamma series needs over 100000 terms or the mixture over 2**20 terms.

**Example:**

```ada
Result : constant Ch.Real_Result :=
  Ch.Pc_Chan (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Foster`

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

**Call:** `Fo.Pc_Foster (E : Ty.Encounter; R : Real) return No.Real_Result`

**Inputs:** 
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

**Units, limits and errors in Ada:** Integral of the principal-axis density times the normal chord mass: p = r sin(t), h = r cos(t), t in [-pi/2, pi/2]. A composite 20-point Gauss rule doubles panels up to ten times. Units: encounter lengths and r in L, covariance in L^2; Pc has no unit. Errors: Invalid_Input for encounter fields in Rust order, then r; No_Value for a zero minor deviation or nonfinite intermediate; No_Convergence for Legendre nodes or composite quadrature.

**Example:**

```ada
Result : constant No.Real_Result :=
  Fo.Pc_Foster (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Equal_Area_Square`

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

**Call:** `Sq.Pc_Equal_Area_Square (E : Ty.Encounter; R : Real) return No.Real_Result`

**Inputs:** 
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

**Units, limits and errors in Ada:** Product of normal masses; half side r*sqrt(pi)/2. Length L, covariance L^2, Pc unitless. Invalid_Input: encounter, r>0, then normal bounds. No_Value: zero minor deviation or nonfinite result; axes errors pass.

**Example:**

```ada
Result : constant No.Real_Result :=
  Sq.Pc_Equal_Area_Square (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Max_Small_Radius`

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

**Call:** `Al.Pc_Max_Small_Radius (E : Ty.Encounter; R : Real) return Al.Pc_Max_Result`

**Inputs:** 
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

**Units, limits and errors in Ada:** d = Mahalanobis distance; q = r / d; det = sxx szz - sxz sxz. pc = q^2 / (e sqrt (det)) and k = d / sqrt (2): the maximum over k. Errors: Invalid_Input for the encounter fields, then "r"; No_Value for zero miss or a result that is not finite.

**Example:**

```ada
Result : constant Al.Pc_Max_Result :=
  Al.Pc_Max_Small_Radius (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Orientation_Bounds`

**In plain words:** [min, max] of the small-radius Pc over rotations of the covariance, for miss along the minor or the major axis.

**Call:** `Al.Pc_Orientation_Bounds (E : Ty.Encounter; R : Real) return Al.Pair_Result`

**Units, limits and errors in Ada:** [min, max] of the small-radius Pc over rotations of the covariance, for miss along the minor or the major axis. Errors: as Pc_Max_Small_Radius; No_Value for a zero eigenvalue.

**Example:**

```ada
Result : constant Al.Pair_Result :=
  Al.Pc_Orientation_Bounds (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Max_Major_Axis`

**In plain words:** Maximum over k for the major axis along the miss, minor variance kept: pc = (r / rho) (r / s2) / (2 sqrt (e)), k = rho / s1.

**Call:** `Al.Pc_Max_Major_Axis (E : Ty.Encounter; R : Real) return Al.Pc_Max_Result`

**Units, limits and errors in Ada:** Maximum over k for the major axis along the miss, minor variance kept: pc = (r / rho) (r / s2) / (2 sqrt (e)), k = rho / s1. Errors: as Pc_Max_Small_Radius; No_Value for zero miss or eigenvalue.

**Example:**

```ada
Result : constant Al.Pc_Max_Result :=
  Al.Pc_Max_Major_Axis (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Max_Orientation_Scale`

**In plain words:** Maximum over orientation and scale: pc = (r / rho)^2 (s1 / s2) / e, k = rho / (s1 sqrt (2)).

**Call:** `Al.Pc_Max_Orientation_Scale (E : Ty.Encounter; R : Real) return Al.Pc_Max_Result`

**Units, limits and errors in Ada:** Maximum over orientation and scale: pc = (r / rho)^2 (s1 / s2) / e, k = rho / (s1 sqrt (2)). Errors: as Pc_Max_Major_Axis.

**Example:**

```ada
Result : constant Al.Pc_Max_Result :=
  Al.Pc_Max_Orientation_Scale (E, R);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Small_Radius_Scaled`

**In plain words:** Pc at covariance k^2 C: (r/k)^2 / (2 sqrt (det)) exp (-(d/k)^2 / 2).

**Call:** `Al.Pc_Small_Radius_Scaled (E : Ty.Encounter; R, K : Real) return Al.Real_Result`

**Units, limits and errors in Ada:** Pc at covariance k^2 C: (r/k)^2 / (2 sqrt (det)) exp (-(d/k)^2 / 2). Errors: encounter fields, then "r", then "k"; No_Value if not finite.

**Example:**

```ada
Result : constant Al.Real_Result :=
  Al.Pc_Small_Radius_Scaled (E, R, K);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Dilution_Scales`

**In plain words:** The scales [k_low, k_high] where the Pc equals the threshold, from both real branches of the Lambert W function.

**Call:** `Al.Pc_Dilution_Scales (E : Ty.Encounter; R, Threshold : Real) return Al.Pair_Result`

**Units, limits and errors in Ada:** The scales [k_low, k_high] where the Pc equals the threshold, from both real branches of the Lambert W function. Errors: encounter fields, "r", "threshold"; No_Value for zero miss, a threshold above the maximum or a value not finite; No_Convergence when the Halley iteration needs over 32 steps.

**Example:**

```ada
Result : constant Al.Pair_Result :=
  Al.Pc_Dilution_Scales (E, R, Threshold);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Pc_Monte_Carlo`

**In plain words:** Counts the simulated draws that pass within the hard-body radius, and gives the chance of a hit with a binomial interval. It has no random generator: the caller gives the normal draws, so the same input gives the same result. Use it as a check on the other Pc functions.

**Call:** `Mc.Pc_Monte_Carlo (Relative : Ty.State; Covariance : Covariance6; R : Real; Normals : Draws; Alpha : Real) return Mc.Monte_Carlo_Result`

**Inputs:**
- `relative`: the mean relative state, with position in `L` and velocity in `L/t`.
- `covariance`: a symmetric 6 by 6 covariance, ordered rx ry rz vx vy vz, in `L^2`, `L^2/t` and `L^2/t^2`.
- `r`: the hard-body radius, in `L`, above 0.
- `normals`: six independent standard normal values for each draw, in order.
- `alpha`: the two-sided failure probability, strictly between 0 and 1.

**Result:** A `Monte_Carlo_Value` with `Hits`, `Samples`, `Pc` (`Hits / Samples`), and the binomial bounds `Low` and `High`, in [0, 1]. No unit.

**It fails when:** an input is not valid. The error names the first bad argument in call order: `relative`, `covariance`, `r`, `normals`, then `alpha`. It also fails when a result is not finite (`NoValue`).

**Units, limits and errors in Ada:** The draws are not random: the same inputs give the same `Value`. Errors: `Invalid_Input` with the name of the argument; `No_Value` when a result is not finite.

**Example:**

```ada
Result : constant Mc.Monte_Carlo_Result :=
  Mc.Pc_Monte_Carlo (Relative, Covariance, R, Normals, Alpha);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Value`

**In plain words:** Identity X, with its units; No_Value if X is not finite.

**Call:** `No.Value (X : Real) return No.Real_Result`

**Units, limits and errors in Ada:** Identity X, with its units; No_Value if X is not finite.

**Example:**

```ada
Result : constant No.Real_Result :=
  No.Value (X);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Normal_Interval`

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

**Call:** `No.Normal_Interval (Lo, Hi : Real) return No.Real_Result`

**Inputs:** 
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

**Units, limits and errors in Ada:** Phi (hi) - Phi (lo), dimensionless; infinite bounds are allowed. Errors: NaN lo, NaN hi, then hi < lo are Invalid_Input; a nonfinite result is No_Value.

**Example:**

```ada
Result : constant No.Real_Result :=
  No.Normal_Interval (Lo, Hi);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Normal_Centred`

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

**Call:** `No.Normal_Centred (Centre, Half : Real) return No.Real_Result`

**Inputs:** 
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

**Units, limits and errors in Ada:** Phi (centre+half) - Phi (centre-half), dimensionless. Errors: nonfinite centre, then nonfinite or negative half are Invalid_Input; a nonfinite result is No_Value.

**Example:**

```ada
Result : constant No.Real_Result :=
  No.Normal_Centred (Centre, Half);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Normal_Upper_Tail`

**In plain words:** Q(x) = erfc (x / sqrt(2)) / 2, dimensionless, including infinities.

**Call:** `No.Normal_Upper_Tail (X : Real) return No.Real_Result`

**Units, limits and errors in Ada:** Q(x) = erfc (x / sqrt(2)) / 2, dimensionless, including infinities. Errors: NaN x is Invalid_Input.

**Example:**

```ada
Result : constant No.Real_Result :=
  No.Normal_Upper_Tail (X);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Normal_Upper_Quantile`

**In plain words:** Solve Q(x) = q in standard deviations, by eight Halley steps.

**Call:** `No.Normal_Upper_Quantile (Q : Real) return No.Real_Result`

**Units, limits and errors in Ada:** Solve Q(x) = q in standard deviations, by eight Halley steps. Errors: q outside (0,1): Invalid_Input; iteration failure: No_Value.

**Example:**

```ada
Result : constant No.Real_Result :=
  No.Normal_Upper_Quantile (Q);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Normal_Quantile`

**In plain words:** Solve Phi(x) = p by -Normal_Upper_Quantile(p), standard deviations.

**Call:** `No.Normal_Quantile (P : Real) return No.Real_Result`

**Units, limits and errors in Ada:** Solve Phi(x) = p by -Normal_Upper_Quantile(p), standard deviations. Errors: p outside (0,1): Invalid_Input; iteration failure: No_Value.

**Example:**

```ada
Result : constant No.Real_Result :=
  No.Normal_Quantile (P);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Apsis_Gap`

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

**Call:** `Sc.Apsis_Gap (A1, E1, A2, E2 : Real) return No.Real_Result`

**Inputs:** 
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

**Units, limits and errors in Ada:** max(q1,q2)-min(Q1,Q2), q=a(1-e), Q=a(1+e), in L; containment -2*a*e. Invalid_Input: finite a>0, 0<=e<1, in order; No_Value: overflow.

**Example:**

```ada
Result : constant No.Real_Result :=
  Sc.Apsis_Gap (A1, E1, A2, E2);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Encounter_Duration`

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

**Call:** `Sc.Encounter_Duration (Miss, Speed, D : Real) return No.Real_Result`

**Inputs:** 
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

**Units, limits and errors in Ada:** 2*sqrt((d-miss)*(d+miss))/speed, or zero if miss>=d, in time units. Invalid_Input: finite miss>=0, speed>0, d>0; No_Value: overflow.

**Example:**

```ada
Result : constant No.Real_Result :=
  Sc.Encounter_Duration (Miss, Speed, D);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Ellipsoid_Entry_Exit`

**In plain words:** Roots of sum(((dr+t*dv)/axes)^2)=1, ordered, in time units.

**Call:** `Sc.Ellipsoid_Entry_Exit (Dr, Dv, Axes : Ty.Vector3) return Sc.Pair_Result`

**Units, limits and errors in Ada:** Roots of sum(((dr+t*dv)/axes)^2)=1, ordered, in time units. dr and axes use L; dv uses L/time. Tangent roots are equal. Invalid_Input: finite dr, dv, then finite axes>0; No_Value: zero velocity, a miss, or a nonfinite intermediate or result.

**Example:**

```ada
Result : constant Sc.Pair_Result :=
  Sc.Ellipsoid_Entry_Exit (Dr, Dv, Axes);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Ellipsoid_Duration`

**In plain words:** 2*sqrt(discriminant)/A, in time units; zero for a miss or tangent.

**Call:** `Sc.Ellipsoid_Duration (Dr, Dv, Axes : Ty.Vector3) return No.Real_Result`

**Units, limits and errors in Ada:** 2*sqrt(discriminant)/A, in time units; zero for a miss or tangent. Units and errors as above, except a miss returns zero.

**Example:**

```ada
Result : constant No.Real_Result :=
  Sc.Ellipsoid_Duration (Dr, Dv, Axes);
--  Test Result.Ok. Read Result.Value, or Error_Text (Result.Err).
```

### `Fabs`

**In plain words:** Absolute value of a real number.

**Call:** `Fo.Fabs (X : Real) return Real`, in the generic `Float_Ops`.

**Units, limits and errors in Ada:** The result has the unit of X. IEEE 754 gives one result for each input.

### `Copysign`

**In plain words:** The magnitude of X with the sign of Sign.

**Call:** `Fo.Copysign (X, Sign : Real) return Real`, in the generic `Float_Ops`.

**Units, limits and errors in Ada:** The result has the unit of X. IEEE 754 gives one result for each input.

### `Round`

**In plain words:** Rounds to the nearest whole number, halves away from zero, as libm `round`.

**Call:** `Fo.Round (X : Real) return Real`, in the generic `Float_Ops`.

**Units, limits and errors in Ada:** The result has the unit of X. IEEE 754 gives one result for each input.

### `Sqrt`

**In plain words:** Correctly rounded square root.

**Call:** `Fo.Sqrt (X : Real) return Real`, in the generic `Float_Ops`.

**Units, limits and errors in Ada:** A negative X gives NaN.

### `Is_Finite`

**In plain words:** True when X is neither infinite nor NaN.

**Call:** `Sup.Is_Finite (X : Real) return Boolean`, in the generic `Support`.

**Units, limits and errors in Ada:** No error is raised.

### `Hypot`

**In plain words:** Length of the hypotenuse of X and Y, that is the square root of X squared plus Y squared.

**Call:** `Sup.Hypot (X, Y : Real) return Real`, in the generic `Support`.

**Units, limits and errors in Ada:** The result has the unit of X and Y. Nonfinite inputs propagate.

### `Mahalanobis`

**In plain words:** The Mahalanobis distance of a checked encounter. The function does not check for finite values.

**Call:** `Sup.Mahalanobis (E : Ty.Encounter) return Real`, in the generic `Support`.

**Units, limits and errors in Ada:** Use `Check_Encounter` first. The result is dimensionless.

### `Ln_Gamma`

**In plain words:** Natural log of the absolute value of the gamma function, for X greater than 0.

**Call:** `Sup.Ln_Gamma (X : Real) return Real`, in the generic `Support`.

**Units, limits and errors in Ada:** X must be greater than 0. The result is dimensionless.

### `Exp_M1`

**In plain words:** exp (X) - 1, without loss of digits near 0.

**Call:** `Sup.Exp_M1 (X : Real) return Real`, in the generic `Support`.

**Units, limits and errors in Ada:** The result is dimensionless.

### `Ln_1P`

**In plain words:** ln (1 + X), without loss of digits near 0.

**Call:** `Sup.Ln_1P (X : Real) return Real`, in the generic `Support`.

**Units, limits and errors in Ada:** The result is dimensionless.

### `Exact`

**In plain words:** Makes an input with no standard deviation.

**Call:** `Exact (Value : Real) return Measured`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Measure`

**In plain words:** Makes an input from a value and its standard deviation.

**Call:** `Measure (Value, Std_Dev : Real) return Measured`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Std_Dev`

**In plain words:** Reads the standard deviation of a result; it raises `Unavailable_Error` for an unavailable output.

**Call:** `Std_Dev (R : Result) return Real`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Nominal`

**In plain words:** Reads the value of an available result.

**Call:** `Nominal (R : Result) return Real`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Image`

**In plain words:** Gives the value, the standard deviation and the note as text.

**Call:** `Image (R : Result) return String`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Unavailable`

**In plain words:** Makes a result that is not available, with its reason.

**Call:** `Unavailable (Reason : String) return Result`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Identity`

**In plain words:** Makes the identity correlation matrix, the default.

**Call:** `Identity (N : Positive) return Correlation`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `First_Bad_Std_Dev`

**In plain words:** Finds the first standard deviation that is negative or not finite.

**Call:** `First_Bad_Std_Dev (S : Vec) return Natural`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Bad_Std_Dev`

**In plain words:** Makes the error that names `std_dev`.

**Call:** `Bad_Std_Dev (Name : Text) return Error`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Correlation_Problem`

**In plain words:** Gives the reason a correlation matrix is not usable.

**Call:** `Correlation_Problem (C : Correlation; N : Positive) return String`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Propagate`

**In plain words:** Combines the gradient, the deviations and the correlation into one deviation.

**Call:** `Propagate (G, S : Vec; C : Correlation) return Real`

**Units, limits and errors in Ada:** see the section Measured inputs.

### `Finish`

**In plain words:** Builds a result and sets the near_limit note.

**Call:** `Finish (...) return Result`

**Units, limits and errors in Ada:** see the section Measured inputs.

## Accuracy

The Ada functions take the same steps as the Rust code. The Ada tests compare each result with the same reference values as the Rust tests, with the same limits. Ada results can differ from Rust results in the last bits.

The batch functions `apsis_gap_batch`, `encounter_duration_batch` and `batch_kernel` are in the Rust library only. `Mahalanobis_3D_Batch` is in Ada.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel

## Release notes

Newest first. Only what an Ada user can see.

- **Ada, not released.** The first Ada release will have the version of the Rust crate, 0.1.1. The Alire crate is `ricemath_conjunction`. It holds all functions of this page. Version 0 makes no promise that the interface stays the same.
- **Rust 0.1.1 (2026-12-08)** and **Rust 0.1.0 (2026-12-07)**: the crate on crates.io. The Ada package follows its functions.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE).

## Technical notes

- The Alire page shows the text of `ada/alire.toml`. More: https://ricemath.com/conjunction
- The tests are in `ada/tests/`. The check that this page names every public function is in `ada/tests/test_docs.adb`.
- The script `tools/check_ada_uncertain_coverage.py` in the gate compares the list of covered functions with the C header.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
