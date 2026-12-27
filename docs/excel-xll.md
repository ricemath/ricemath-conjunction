# Excel XLL

## Install

The XLL supports **64-bit Excel for Windows desktop only**. It is not published.
It is not signed and is never code-signed. The build has no signing step or
certificate placeholder.

Do these steps by hand on your computer.

1. Copy `ricemath_conjunction.xll` to a trusted folder on the Windows computer.
2. The add-in is never signed. For a downloaded file, right-click the XLL,
   select **Properties**, tick **Unblock**, then select **Apply** and **OK**.
   Do this before adding the XLL to Excel. The checkbox appears when Windows
   has marked the file as downloaded.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. Select
   **Excel Add-ins** in Manage, then **Go > Browse**, and choose the XLL.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Check that
   the file is the build from the maker of this library; follow the computer's trust policy.
   If organizational policy blocks unsigned add-ins, ask its administrator.
5. Keep only one of the Office.js add-in and XLL loaded for these function names.

## Which route

Use the Office.js add-in where available on Excel for the web, Mac and Windows.
Use the XLL on Windows desktop when you want local computation without a web
server; it is the faster route for large sheets. Both routes use the names
`CONJUNCTION.<ID>`. Load only one route at a time to avoid name collisions.

## Functions

All calculations use f64 (`double`). Choose one length unit `L` and time unit
`t` for a call. Probabilities, eccentricities and scale factors are dimensionless;
angles are radians. Scalar arguments are numbers. Record arguments are numeric
ranges, flattened in row order; a row or column with the required count works.
There are no enum selector arguments to these UDFs.

| Record | Values in order | Units |
|---|---|---|
| `e` | `xm, zm, sxx, sxz, szz` | `L, L, L², L², L²` |
| `s`, `s1`, `s2` | `rx, ry, rz, vx, vy, vz` | position `L`, velocity `L/t` |
| `c`, `c1`, `c2`, `c1_rtn`, `c2_rtn` | `xx, xy, xz, yy, yz, zz` | `L²` |
| `dr`, `axes` | `x, y, z` | `L` |
| `dv` | `x, y, z` | `L/t` |

Every C function below has the prefix `rm_conjunction_`. Inputs follow the listed
order; the C API additionally takes output and optional error-detail pointers.
See [the C API](c-api.md) for input checks and method limitations. Small-radius
approximations and their maxima can exceed one outside that regime. Chan uses
the equal-area isotropic model; the equal-area square is a separate approximation.

| Excel name | Arguments (units beyond records above) | C function |
|---|---|---|
| `CONJUNCTION.PRINCIPAL_2D` | `sxx, sxy, syy` (`L²`) | `rm_conjunction_principal_2d` |
| `CONJUNCTION.PC_MONTE_CARLO` | `relative, covariance, r, normals, alpha` | `rm_conjunction_pc_monte_carlo` |
| `CONJUNCTION.MAHALANOBIS_2D` | `e` | `rm_conjunction_mahalanobis_2d` |
| `CONJUNCTION.PC_SMALL_RADIUS` | `e, r` (`L`) | `rm_conjunction_pc_small_radius` |
| `CONJUNCTION.PC_MAX_SMALL_RADIUS` | `e, r` (`L`) | `rm_conjunction_pc_max_small_radius` |
| `CONJUNCTION.PC_ORIENTATION_BOUNDS` | `e, r` (`L`) | `rm_conjunction_pc_orientation_bounds` |
| `CONJUNCTION.PC_MAX_MAJOR_AXIS` | `e, r` (`L`) | `rm_conjunction_pc_max_major_axis` |
| `CONJUNCTION.PC_MAX_ORIENTATION_SCALE` | `e, r` (`L`) | `rm_conjunction_pc_max_orientation_scale` |
| `CONJUNCTION.PC_SMALL_RADIUS_SCALED` | `e, r` (`L`), `k` (scale) | `rm_conjunction_pc_small_radius_scaled` |
| `CONJUNCTION.PC_DILUTION_SCALES` | `e, r` (`L`), `threshold` (probability) | `rm_conjunction_pc_dilution_scales` |
| `CONJUNCTION.PC_CHAN` | `e, r` (`L`) | `rm_conjunction_pc_chan` |
| `CONJUNCTION.NORMAL_INTERVAL` | `lo, hi` (standard deviations) | `rm_conjunction_normal_interval` |
| `CONJUNCTION.NORMAL_CENTRED` | `centre, half` (standard deviations) | `rm_conjunction_normal_centred` |
| `CONJUNCTION.NORMAL_UPPER_TAIL` | `x` (standard deviations) | `rm_conjunction_normal_upper_tail` |
| `CONJUNCTION.NORMAL_UPPER_QUANTILE` | `q` (probability) | `rm_conjunction_normal_upper_quantile` |
| `CONJUNCTION.NORMAL_QUANTILE` | `p` (probability) | `rm_conjunction_normal_quantile` |
| `CONJUNCTION.MAHALANOBIS_3D` | `r1, r2` (`L`), `c1, c2` (`L²`) | `rm_conjunction_mahalanobis_3d` |
| `CONJUNCTION.MAHALANOBIS_3D_COMBINED` | `r` (`L`), `c` (`L²`) | `rm_conjunction_mahalanobis_3d_combined` |
| `CONJUNCTION.MAHALANOBIS_3D_TAIL` | `d` (standard deviations) | `rm_conjunction_mahalanobis_3d_tail` |
| `CONJUNCTION.PC_FOSTER` | `e, r` (`L`) | `rm_conjunction_pc_foster` |
| `CONJUNCTION.APSIS_GAP` | `a1` (`L`), `e1`, `a2` (`L`), `e2` (eccentricities) | `rm_conjunction_apsis_gap` |
| `CONJUNCTION.ENCOUNTER_DURATION` | `miss` (`L`), `speed` (`L/t`), `d` (`L`) | `rm_conjunction_encounter_duration` |
| `CONJUNCTION.ELLIPSOID_ENTRY_EXIT` | `dr, dv, axes` | `rm_conjunction_ellipsoid_entry_exit` |
| `CONJUNCTION.ELLIPSOID_DURATION` | `dr, dv, axes` | `rm_conjunction_ellipsoid_duration` |
| `CONJUNCTION.PC_EQUAL_AREA_SQUARE` | `e, r` (`L`) | `rm_conjunction_pc_equal_area_square` |
| `CONJUNCTION.CLOSEST_APPROACH` | `s1, s2` | `rm_conjunction_closest_approach` |
| `CONJUNCTION.ENCOUNTER_FRAME` | `s1, s2` | `rm_conjunction_encounter_frame` |
| `CONJUNCTION.RTN_FRAME` | `s` | `rm_conjunction_rtn_frame` |
| `CONJUNCTION.COV_RTN_TO_INERTIAL` | `s, c` | `rm_conjunction_cov_rtn_to_inertial` |
| `CONJUNCTION.COV_INERTIAL_TO_RTN` | `s, c` | `rm_conjunction_cov_inertial_to_rtn` |
| `CONJUNCTION.ENCOUNTER_PLANE_RTN` | `s1, s2, c1_rtn, c2_rtn` | `rm_conjunction_encounter_plane_rtn` |
| `CONJUNCTION.RELATIVE_STATE_RTN` | `s1, s2` | `rm_conjunction_relative_state_rtn` |
| `CONJUNCTION.MISS_VECTOR_RTN` | `s1, s2` | `rm_conjunction_miss_vector_rtn` |
| `CONJUNCTION.ENCOUNTER_PLANE` | `s1, s2, c1, c2` | `rm_conjunction_encounter_plane` |

Results with multiple fields spill into one row: principal variances and angle;
maximum `pc, k`; bounds or scales `lo, hi`; entry and exit times; closest approach
`t, miss, speed`; frame `x[3], y[3], z[3]`; covariance's six fields; encounter's
five fields; relative state's six fields; or miss vector's three fields.
Mahalanobis distance is in standard deviations, apsis gap in `L`, durations and
entry/exit times in `t`. Other scalar results are probabilities or quantiles.

### Caller-draw Monte Carlo

`=CONJUNCTION.PC_MONTE_CARLO(A1:F1,A3:F8,1,A10:F10,0.05)`

Put six zeros in A1:F1, a 6 by 6 zero matrix in A3:F8, and six zeros in A10:F10.
The call returns one row: `hits, samples, pc, lo, hi`. For this example it returns:

```text
PC_MONTE_CARLO zero covariance: 1 1 1 0 1
```

`relative` contains position in `L` and velocity in `L/t`. The symmetric 6 by 6
covariance uses the order `rx, ry, rz, vx, vy, vz`, read by rows. Its blocks have
units `L²`, `L²/t` and `L²/t²`. The radius `r` is positive and uses `L`.
`normals` contains six finite standard normal values per sample. The caller supplies
the draws. Each sample uses the minimum distance on a straight path over all time;
a distance strictly below the radius is a hit. `alpha` is in `(0,1)`.
The dimensionless confidence bounds are conservative. Their statistical meaning
requires independent normal draws. This zero-covariance example is deterministic.
Invalid shapes, nonnumeric cells, invalid covariance or radius, and nonfinite draws
return `#NUM!`. A failed range conversion or memory allocation returns `#VALUE!`.
Only double precision is offered because Excel numbers use double precision.

## Uncertainty

Existing formulas do not change: `=CONJUNCTION.NORMAL_QUANTILE(0.975)` gives the same number as before.

A cell holds one number, so the plain name cannot also return a standard deviation. Each function that can
take measured inputs has a second name that ends in `_U`. Its arguments are the inputs in the same order as
the plain function, then one standard deviation for each input in the same order. A record such as `e` takes a
second range of the same size. A standard deviation has the unit of its input. An empty standard deviation
cell counts as 0, which means an exact input.

| Plain formula | Uncertain formula |
|---|---|
| `=CONJUNCTION.NORMAL_QUANTILE(0.975)` | `=CONJUNCTION.NORMAL_QUANTILE_U(0.975, 0.001)` |
| `=CONJUNCTION.PC_CHAN(A1:E1, 0.5)` | `=CONJUNCTION.PC_CHAN_U(A1:E1, 0.5, A2:E2, 0.01)` |

The result has one row for each output and three columns: value, std_dev and note. The value has the same
bits as the plain result. The note is empty, or it is `near_limit: input <name>` when the input, plus or minus
two standard deviations, leaves its range; the result is still complete. An output that is not available shows
`#N/A` in the first two cells and the reason in the note cell. A call with no output left, a negative,
infinite or NaN standard deviation, or an invalid nominal value gives `#NUM!`; the XLL cannot attach text to
an error value, so the reason is the one given for the plain call and for `std_dev` in the C library.

| Name | Arguments |
|---|---|
| `CONJUNCTION.PC_SMALL_RADIUS_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_CHAN_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_FOSTER_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_EQUAL_AREA_SQUARE_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_MAX_SMALL_RADIUS_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_ORIENTATION_BOUNDS_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_MAX_MAJOR_AXIS_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_MAX_ORIENTATION_SCALE_U` | `e, r, e_sd, r_sd` |
| `CONJUNCTION.PC_SMALL_RADIUS_SCALED_U` | `e, r, k, e_sd, r_sd, k_sd` |
| `CONJUNCTION.PC_DILUTION_SCALES_U` | `e, r, threshold, e_sd, r_sd, threshold_sd` |
| `CONJUNCTION.PRINCIPAL_2D_U` | `sxx, sxy, syy, sxx_sd, sxy_sd, syy_sd` |
| `CONJUNCTION.NORMAL_INTERVAL_U` | `lo, hi, lo_sd, hi_sd` |
| `CONJUNCTION.NORMAL_CENTRED_U` | `centre, half, centre_sd, half_sd` |
| `CONJUNCTION.NORMAL_UPPER_TAIL_U` | `x, x_sd` |
| `CONJUNCTION.NORMAL_UPPER_QUANTILE_U` | `q, q_sd` |
| `CONJUNCTION.NORMAL_QUANTILE_U` | `p, p_sd` |
| `CONJUNCTION.APSIS_GAP_U` | `a1, e1, a2, e2, a1_sd, e1_sd, a2_sd, e2_sd` |
| `CONJUNCTION.ENCOUNTER_DURATION_U` | `miss, speed, d, miss_sd, speed_sd, d_sd` |

A plain call and a call with uncertainty for each function are in `docs/pages/excel-xll-examples.md`.

The functions without a `_U` form are `MAHALANOBIS_2D`, `ELLIPSOID_ENTRY_EXIT`, `ELLIPSOID_DURATION`,
`CLOSEST_APPROACH`, `ENCOUNTER_FRAME`, `RTN_FRAME`, `COV_RTN_TO_INERTIAL`, `COV_INERTIAL_TO_RTN`,
`ENCOUNTER_PLANE_RTN`, `ENCOUNTER_PLANE`, `RELATIVE_STATE_RTN`, `MISS_VECTOR_RTN` and `PC_MONTE_CARLO`: the
library has no propagation for them.

## Errors

`#NUM!` means invalid numerical inputs or no value for the given geometry. A
wrong-sized record or a record containing a nonnumeric cell also gives `#NUM!`.
`#VALUE!` means coercion failed, convergence failed, or another boundary error
occurred. The XLL returns Excel errors, not C status codes or error-detail text.

For reference, the declaration enum numbers are `xltypeNum=1`, `xltypeStr=2`,
`xltypeErr=16`, `xltypeMulti=64`, `xltypeInt=2048`, `xlretSuccess=0`,
`xlerrValue=15`, `xlerrNum=36`, `xlFree=0x4000`, `xlCoerce=0x4002`,
`xlGetName=0x4009`, and `xlfRegister=149` (`xlSpecial=0x4000`). C error kinds
are 0 success, 1 invalid input, 2 no value, 3 no convergence, 4 null pointer,
5 panic, and 6 unknown error; the XLL maps kinds 1 and 2 to `#NUM!` and the
other failures to `#VALUE!`.

## The declarations

[`xll_abi.h`](../excel-xll/src/xll_abi.h) contains the project's own interface
text for the public Excel C API reference, restricted to the subset used here.
No Microsoft SDK file is in the tree or fetched for the build. The declarations
are project code under `MIT OR Apache-2.0`, like the rest of this repository;
they do not incorporate a Microsoft SDK licence or SDK implementation.
Compile-time size checks pin UTF-16 code units to 2 bytes, `XLOPER12` to 32 bytes,
and its type tag offset to 24 bytes on 64-bit Windows. Record-size checks also
pin the contiguous-double C layouts. The Wine harness checks registration and
packing; it is a host double, not a test inside an installed copy of Excel.

## Example

The harness calls NORMAL_INTERVAL, APSIS_GAP and PC_CHAN from three different
modules, then checks PC_CHAN with radius -1. The Chan encounter is
`xm=1, zm=0, sxx=1, sxz=0, szz=1`, radius 0.5 in the same length unit.
For example, with those five values in A1:E1, enter
`=CONJUNCTION.PC_CHAN(A1:E1,0.5)` in Excel. The example prints numeric results
with 12 significant digits through the exported UDFs, then the Excel error:

<!-- expected output of the XLL harness example -->
```text
NORMAL_INTERVAL(-1,1): 0.682689492137
APSIS_GAP(10,0.1,20,0.2): 5
PC_CHAN({1,0,1,0,1},0.5): 0.0734726020434
PC_CHAN invalid radius: #NUM!
```

## Technical notes

### Build

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), the installed Rust
`x86_64-pc-windows-gnu` target and Wine. The gate builds the static C library:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-conjunction-capi
```

It obtains the native link libraries with `cargo rustc` and
`--crate-type staticlib -- --print native-static-libs`, then cross-compiles
`excel-xll/src/xll.c` as a shared library. The output is
`target/xll/ricemath_conjunction.xll`; the host double is `target/xll/harness.exe`.
Missing cross-build tools cause those gate steps to report a skip. A gate ending
in `GATE GREEN` with skipped XLL steps does not verify the Windows binary.

### Lint and tests

The gate uses GCC C11, `-O2`, `-Wall -Wextra -Wpedantic -Werror`, plus
`-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion
-Wvla -fanalyzer`. It runs clang-tidy with `excel-xll/.clang-tidy` and cppcheck
with `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11` when installed.
Exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>`; the lint baseline may not grow.

The harness checks all 30 registrations, return bits against the C API, invalid
inputs, and every fixture row against independently generated reference values.
`excel-xll/tests/docs.c` checks this guide's registered names and the example
below, and reports the first differing line. Run from the repository root, as
the gate does, so the relative document and fixture paths resolve:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-conjunction-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_conjunction.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml`; the tests need neither .NET nor an HTML engine.
When `/run/user/<id>/wine` cannot be created, the gate loads
`excel-xll/tests/wine_redir.c` and maps that server directory to
`/tmp/ricemath-xll-wine` (a short socket path owned by the user).
