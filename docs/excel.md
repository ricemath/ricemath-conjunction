# Excel Office.js add-in

The private add-in in `excel/` calls the [WebAssembly wrapper](wasm.md) over the Rust core.
The namespace is `CONJUNCTION`. Calculations use double precision (`f64`) only.
Use one consistent length unit L and time unit t; velocities use L/t, covariance entries L²,
angles radians, and probabilities have no unit. The model uses linear relative motion during
short encounters; it does not propagate orbits.

## Status

Nothing is published: no AppSource listing and no npm package. The Office.js chain contains
custom functions, generated metadata, a manifest, a shared runtime page, and Node checks.
The native XLL chain follows this Office.js chain and has separate build and host requirements.
The gate checks the add-in without Excel; owner sideload checks are still needed in Excel.

## Functions

Every Excel name below has the `CONJUNCTION.` prefix. Arguments appear in call order.
Unless stated otherwise, numeric inputs must be finite. Common argument records are:

- `e`: Encounter, `xm, zm` in L, `sxx, sxz, szz` in L²; positive variances and determinant.
- `s`, `s1`, `s2`: State, position `r = [x,y,z]` in L and velocity `v = [x,y,z]` in L/t;
  states share an epoch and inertial axes.
- `c`, `c1`, `c2`: Cov3, `xx, xy, xz, yy, yz, zz` in L²; nonnegative variances and
  two-by-two principal minors. Covariances of different objects are independent.
- `r`: hard-body radius in L, strictly positive. Small-radius methods require a radius small
  against the standard deviations; their approximations and maxima may exceed one.
- `dr`, `dv`, `axes`: three components, respectively in L, L/t, L; `dv` is nonzero and every
  semi-axis is strictly positive.

The generated metadata marks record and vector arguments as numeric matrices. The current dispatch
functions accept the JavaScript wrapper's records (`e`, `s`, `c`) and vectors directly; they do not
convert worksheet range matrices to records. The Node example below uses scalar arguments, including
an array result. Record and vector worksheet calls require host validation and range adaptation before
use; the table describes the current dispatch API rather than promising worksheet range conversion.

| Excel name | Arguments, units and ranges | Rust function | Result |
| --- | --- | --- | --- |
| `CONJUNCTION.PRINCIPAL_2D` | `sxx, sxy, syy` (L²), variances ≥ 0, `sxy² ≤ sxx syy` | `principal_2d` | Row: major variance, minor variance (L²), angle in (-π/2, π/2] |
| `CONJUNCTION.MAHALANOBIS_2D` | `e` | `mahalanobis_2d` | Distance in standard deviations |
| `CONJUNCTION.PC_SMALL_RADIUS` | `e, r` | `pc_small_radius` | Small-radius Pc |
| `CONJUNCTION.PC_MAX_SMALL_RADIUS` | `e, r`; nonzero miss | `pc_max_small_radius` | Row: maximum Pc, deviation scale k |
| `CONJUNCTION.PC_ORIENTATION_BOUNDS` | `e, r` | `pc_orientation_bounds` | Column: minimum, maximum small-radius Pc |
| `CONJUNCTION.PC_MAX_MAJOR_AXIS` | `e, r` | `pc_max_major_axis` | Row: maximum small-radius Pc, major-deviation scale k |
| `CONJUNCTION.PC_MAX_ORIENTATION_SCALE` | `e, r`; nonzero miss | `pc_max_orientation_scale` | Row: maximum small-radius Pc, deviation scale k |
| `CONJUNCTION.PC_SMALL_RADIUS_SCALED` | `e, r, k`; dimensionless k > 0 | `pc_small_radius_scaled` | Small-radius Pc at covariance k² C |
| `CONJUNCTION.PC_DILUTION_SCALES` | `e, r, threshold`; dimensionless threshold > 0, at most the maximum; nonzero miss | `pc_dilution_scales` | Column: low, high deviation scales |
| `CONJUNCTION.PC_CHAN` | `e, r` | `pc_chan` | Equal-area isotropic model Pc |
| `CONJUNCTION.NORMAL_INTERVAL` | `lo, hi` (standard deviations), not NaN, `hi ≥ lo`; infinite bounds allowed | `normal_interval` | Probability in [lo, hi] |
| `CONJUNCTION.NORMAL_CENTRED` | `centre, half` (standard deviations), half ≥ 0 | `normal_centred` | Probability within half of centre |
| `CONJUNCTION.NORMAL_UPPER_TAIL` | `x` (standard deviations), not NaN; infinity allowed | `normal_upper_tail` | Probability above x |
| `CONJUNCTION.NORMAL_UPPER_QUANTILE` | `q` (dimensionless), 0 < q < 1 | `normal_upper_quantile` | Upper-tail threshold in standard deviations |
| `CONJUNCTION.NORMAL_QUANTILE` | `p` (dimensionless), 0 < p < 1 | `normal_quantile` | Cumulative quantile in standard deviations |
| `CONJUNCTION.PC_FOSTER` | `e, r` | `pc_foster` | Numerically integrated hard-body disk Pc |
| `CONJUNCTION.APSIS_GAP` | `a1, e1, a2, e2`; semimajor axes in L > 0, eccentricities dimensionless in [0, 1) | `apsis_gap` | Gap in L; positive means disjoint orbit shells |
| `CONJUNCTION.ENCOUNTER_DURATION` | `miss, speed, d`; miss in L ≥ 0, speed in L/t > 0, sphere radius d in L > 0 | `encounter_duration` | Duration in t; zero for tangent or outside path |
| `CONJUNCTION.ELLIPSOID_ENTRY_EXIT` | `dr, dv, axes`; path must intersect | `ellipsoid_entry_exit` | Column: entry, exit in t; negative times and tangency allowed |
| `CONJUNCTION.ELLIPSOID_DURATION` | `dr, dv, axes` | `ellipsoid_duration` | Duration in t; zero for miss or tangency |
| `CONJUNCTION.PC_EQUAL_AREA_SQUARE` | `e, r` | `pc_equal_area_square` | Probability over equal-area square on principal axes |
| `CONJUNCTION.CLOSEST_APPROACH` | `s1, s2`; distinct velocities | `closest_approach` | Row: time (t, may be negative), miss (L), speed (L/t) |
| `CONJUNCTION.ENCOUNTER_FRAME` | `s1, s2`; distinct velocities; zero miss allowed | `encounter_frame` | Row: x, y, z axes (nine dimensionless components) |
| `CONJUNCTION.RTN_FRAME` | `s`; nonzero position and angular momentum | `rtn_frame` | Row: R, T, N axes (nine dimensionless components) |
| `CONJUNCTION.COV_RTN_TO_INERTIAL` | `s, c`; RTN frame must exist | `cov_rtn_to_inertial` | Row: xx, xy, xz, yy, yz, zz (L²) |
| `CONJUNCTION.COV_INERTIAL_TO_RTN` | `s, c`; RTN frame must exist | `cov_inertial_to_rtn` | Row: xx, xy, xz, yy, yz, zz (L²) |
| `CONJUNCTION.ENCOUNTER_PLANE_RTN` | `s1, s2, c1_rtn, c2_rtn`; each covariance in its object's RTN frame; frames must exist, distinct velocities | `encounter_plane_rtn` | Row: xm, zm (L), sxx, sxz, szz (L²) |
| `CONJUNCTION.RELATIVE_STATE_RTN` | `s1, s2`; object 1 RTN frame must exist | `relative_state_rtn` | Row: relative position (L), velocity (L/t); no rotating-frame correction |
| `CONJUNCTION.MISS_VECTOR_RTN` | `s1, s2`; object 1 RTN frame must exist, distinct velocities | `miss_vector_rtn` | Column: x, y, z miss (L) on epoch RTN axes |
| `CONJUNCTION.ENCOUNTER_PLANE` | `s1, s2, c1, c2`; inertial covariances, distinct velocities | `encounter_plane` | Row: xm, zm (L), sxx, sxz, szz (L²) |

Rows spill horizontally and columns vertically. Leave their destination cells clear. Scalars occupy
one cell. All calculations dispatch to Rust; see the core function documentation for numerical limits.

## Errors

| Failure from the wrapper | Excel cell |
| --- | --- |
| `invalid_input` | `#NUM!` |
| `no_value` (valid input without a result) | `#NUM!` |
| `no_convergence` and every other `ConjunctionError` kind, including `bad_call` | `#VALUE!` |

The hover message is `input: reason` when an input name is present, otherwise just the reason.
The runtime creates a native `CustomFunctions.Error` using that message and code. For example,
a negative `sxx` in `PRINCIPAL_2D` identifies `sxx` in the `#NUM!` message. `#N/A` is supported by
the error factory but is not selected by the current wrapper mapping. Unrelated JavaScript errors
and wasm traps pass through; they have no guaranteed mapped cell or hover message.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and the compiled
`register.js`. After `Office.onReady`, registration fetches the wasm module beside the page,
loads it, calls `setEngine`, installs the native Excel error factory, and associates every id.
The functions call only the wrapper's `f64` members.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json` from the
custom-function JSDoc in `excel/src/`. Its `--check` mode rejects drift. The manifest connects
that metadata, the script and the page to namespace `CONJUNCTION` with a long-lived shared runtime.
The build preserves their relative paths and copies the wrapper and wasm module.

The Rust core and wasm wrapper supply the result bits. The Node fixture replay compares all f64
results with the native Rust results, including signed zero, and checks mapped errors. No JavaScript
math implementation replaces Rust. The example rounds only its printed display to 12 significant digits.

## Build and sideload

These are owner steps, not run by the gate as a sideload workflow. The gate separately runs the
local add-in build and offline manifest checks. Use Node 22 with TypeScript stripping support,
the host tools below, and an installed Rust `wasm32-unknown-unknown` target.

1. Build the private wasm module offline and copy it to the location the add-in builder reads:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-conjunction-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm target/wasm/ricemath_conjunction_wasm.wasm
   ```

2. Put the host tools on PATH and build from the repository root:

   ```sh
   export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The builder prints a skip if the wasm file is absent; supply it before sideloading.

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a locally trusted certificate.
   Use the owner's HTTPS server. Preserve the layout: the page is
   `https://localhost:3000/excel/src/functions.html`, the script is beside it, and the metadata is
   `https://localhost:3000/excel/generated/functions.json`. These manifest URLs are sideload
   placeholders, not published service endpoints.
4. In an Excel host with CustomFunctionsRuntime and SharedRuntime support, choose
   **Insert > Add-ins > Upload My Add-in** and select the built `target/excel/dist/excel/manifest.xml`.
   Host menus and sideload availability need an owner check. Try the scalar formulas below and confirm
   their spill output and error hover messages.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml` is an owner check.
   It is not run by the gate. The local manifest check is not a substitute for Office validation.

Do not publish the add-in or the private npm package as part of these checks.

## Lint and tests

Install the development tools in the host prefix as a separate owner step:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The gate never runs `npm install`. `RICEMATH_JS_TOOLS` can select a different host prefix.
From the repository root run:

```sh
nice -n 10 tools/gate.sh
```

The Excel gate steps check generated metadata, run `tsc --strict --noEmit` on the runtime and tests,
scan lint exceptions, run strict typescript-eslint and `prettier --check excel`, check the manifest,
run every `excel/tests/*.test.ts` with Node over the wasm module, and build `target/excel/dist`.
Missing optional host tools or the wasm target produce explicit `SKIPPED:` messages.
A successful full gate ends with `GATE GREEN`.

The only lint exception syntax is `// eslint-disable-next-line <rule> -- <reason>`.
Keep any exception on the next affected line with a concrete reason. This example needs none.

After building wasm, run the Node checks without Excel:

```sh
RICEMATH_CONJUNCTION_WASM="$PWD/target/wasm/ricemath_conjunction_wasm.wasm" \
RICEMATH_CONJUNCTION_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
node --experimental-strip-types --test excel/tests/*.test.ts
```

The fixture result file is generated by the wasm step of the gate, not typed by hand.
`dispatch.test.ts` checks dispatch and error mapping; `replay.test.ts` checks native bits;
`addin.test.ts` checks metadata, manifest, build and registration. `docs.test.ts` runs the example,
compares each output line, proves a changed line reports its number, compares the source block,
and checks that this document names every generated id and the required sections.
These tests use `node:test` and need no Excel host.

## Example

Run the checked example from the repository root:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_conjunction_wasm.wasm
```

The five successful formulas cover covariance principal axes, normal probabilities and quantiles,
and orbit screening. Commas separate spill cells in the printed principal-axis row. The last two
rows show a real invalid-input error and an intentionally unknown wrapper dispatch through the same
Excel error mapper. The dispatch row demonstrates `#VALUE!`; it is not a worksheet formula.
The text following each error code is the hover message. `docs.test.ts` checks the output and the
complete example source below.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Value (12 significant digits) or error with hover message
=CONJUNCTION.PRINCIPAL_2D(4,0,1) | 4.00000000000, 1.00000000000, 0.00000000000
=CONJUNCTION.NORMAL_INTERVAL(-1,1) | 0.682689492137
=CONJUNCTION.NORMAL_QUANTILE(0.975) | 1.95996398454
=CONJUNCTION.APSIS_GAP(10,0.1,15,0.1) | 2.50000000000
=CONJUNCTION.ENCOUNTER_DURATION(3,2,5) | 4.00000000000
=CONJUNCTION.PRINCIPAL_2D(-1,0,1) | #NUM!: sxx: must be finite and at least 0
Wrapper dispatch failure (unknown function) | #VALUE!: unknown function name
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/conjunction.js";
import { call, setEngine } from "../src/engine.ts";
import {
  apsis_gap,
  encounter_duration,
  normal_interval,
  normal_quantile,
  principal_2d,
} from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm) throw new Error("usage: example.ts <ricemath_conjunction_wasm.wasm>");
const module = await load(readFileSync(wasm));
setEngine(module);

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const format = (x: number): string => x.toPrecision(12);
    const text =
      typeof value === "number"
        ? format(value)
        : value.map((row: number[]): string => row.map(format).join(", ")).join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Value (12 significant digits) or error with hover message");
cell("=CONJUNCTION.PRINCIPAL_2D(4,0,1)", (): number[][] => principal_2d(4, 0, 1));
cell("=CONJUNCTION.NORMAL_INTERVAL(-1,1)", (): number => normal_interval(-1, 1));
cell("=CONJUNCTION.NORMAL_QUANTILE(0.975)", (): number => normal_quantile(0.975));
cell("=CONJUNCTION.APSIS_GAP(10,0.1,15,0.1)", (): number => apsis_gap(10, 0.1, 15, 0.1));
cell("=CONJUNCTION.ENCOUNTER_DURATION(3,2,5)", (): number => encounter_duration(3, 2, 5));
cell("=CONJUNCTION.PRINCIPAL_2D(-1,0,1)", (): number[][] => principal_2d(-1, 0, 1));
// Exercise a wrapper dispatch failure through the same Excel error mapping.
cell("Wrapper dispatch failure (unknown function)", (): number[][] =>
  call((): number[][] => [module.f64.call("unknown", [])]),
);
```
