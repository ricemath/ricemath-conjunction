import type { Encounter } from "../../wasm/js/conjunction.js";
import { call, cellError, engine } from "./engine.ts";

/** One cell of an uncertain result: a number, the note text or an Excel error. */
export type Cell = number | string | Error;

type Record_ = Record<string, unknown>;
interface Warning {
  output: string;
  input: string;
}
interface Unavailable {
  output: string;
  input: string;
  reason: string;
}
interface Result {
  value: unknown;
  stdDev: unknown;
  warnings: readonly Warning[];
  unavailable: readonly Unavailable[];
}
const ENCOUNTER = ["xm", "zm", "sxx", "sxz", "szz"] as const;

function cells(x: unknown): unknown[] {
  if (Array.isArray(x)) return (x as unknown[]).flat();
  if (x !== null && typeof x === "object") return ENCOUNTER.map((f) => (x as Record_)[f]);
  return [x];
}
function blank(x: unknown): boolean {
  return x === undefined || x === null || x === "";
}
function number_(x: unknown, what: string): number {
  if (typeof x === "number") return x;
  throw cellError("#NUM!", `${what}: must be a number`);
}
/** Pair each value cell with its standard deviation cell; an empty deviation is 0. */
function measured(label: string, v: unknown, d: unknown): { value: number; stdDev: number }[] {
  const values = cells(v);
  let devs = cells(d);
  if (devs.length === 1 && blank(devs[0])) devs = values.map(() => 0);
  if (devs.length !== values.length)
    throw cellError("#NUM!", `std_dev: ${label}_sd needs ${String(values.length)} cells`);
  return values.map((value, i) => ({
    value: number_(value, label),
    stdDev: blank(devs[i]) ? 0 : number_(devs[i], `std_dev of ${label}`),
  }));
}
function field(x: unknown, name: string, i: number): unknown {
  if (Array.isArray(x)) return (x as unknown[])[i];
  if (x !== null && typeof x === "object") return (x as Record_)[name];
  return x;
}
/**
 * Call the uncertain form of one function and lay the outputs out as rows of value, std_dev, note.
 * The nominal value has the bits of the plain call: both come from the same engine function.
 */
export function uncertain(
  member: string,
  outputs: readonly string[],
  values: readonly unknown[],
  devs: readonly unknown[],
  labels: readonly string[],
): Cell[][] {
  return call((): Cell[][] => {
    const args = values.map((v, i) => {
      const m = measured(labels[i] ?? "", v, devs[i]);
      if (labels[i] !== "e") return m[0];
      const enc: Record_ = {};
      ENCOUNTER.forEach((f, j) => {
        enc[f] = m[j];
      });
      return enc;
    });
    const f64 = engine().f64 as unknown as Record<string, (...a: unknown[]) => Result>;
    const result = f64[member]?.(...args);
    if (!result) throw cellError("#VALUE!", `${member}: no uncertain form`);
    return outputs.map((name, i): Cell[] => {
      const key = (w: { output: string }): boolean => w.output === name || w.output === String(i);
      const gone = result.unavailable.find(key);
      if (gone) {
        return [cellError("#N/A", gone.reason), cellError("#N/A", gone.reason), gone.reason];
      }
      const warn = result.warnings.find(key);
      return [
        number_(field(result.value, name, i), name),
        number_(field(result.stdDev, name, i), name),
        warn ? `near_limit: input ${warn.input || "unknown"}` : "",
      ];
    });
  });
}

/** Return the covariance eigenvalues and major-axis angle with standard deviations.
 * @customfunction PRINCIPAL_2D_U
 * @param sxx Variance in L^2; same as the plain function.
 * @param sxy Covariance in L^2; same as the plain function.
 * @param syy Variance in L^2; same as the plain function.
 * @param sxx_sd Standard deviation of sxx, same unit as sxx; an empty cell counts as 0.
 * @param sxy_sd Standard deviation of sxy, same unit as sxy; an empty cell counts as 0.
 * @param syy_sd Standard deviation of syy, same unit as syy; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function principal_2d_u(
  sxx: number,
  sxy: number,
  syy: number,
  sxx_sd: number,
  sxy_sd: number,
  syy_sd: number,
): Cell[][] {
  return uncertain(
    "principal2d",
    ["var_major", "var_minor", "angle"],
    [sxx, sxy, syy],
    [sxx_sd, sxy_sd, syy_sd],
    ["sxx", "sxy", "syy"],
  );
}
/** Approximate collision probability with its standard deviation.
 * @customfunction PC_SMALL_RADIUS_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_small_radius_u(
  e: Encounter,
  r: number,
  e_sd: Encounter,
  r_sd: number,
): Cell[][] {
  return uncertain("pcSmallRadius", ["pc"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Maximize the small-radius probability over covariance scales, with standard deviations.
 * @customfunction PC_MAX_SMALL_RADIUS_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_max_small_radius_u(
  e: Encounter,
  r: number,
  e_sd: Encounter,
  r_sd: number,
): Cell[][] {
  return uncertain("pcMaxSmallRadius", ["pc", "k"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Bound the small-radius probability over covariance rotations, with standard deviations.
 * @customfunction PC_ORIENTATION_BOUNDS_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_orientation_bounds_u(
  e: Encounter,
  r: number,
  e_sd: Encounter,
  r_sd: number,
): Cell[][] {
  return uncertain("pcOrientationBounds", ["0", "1"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Maximize the small-radius probability over the major standard deviation, with standard deviations.
 * @customfunction PC_MAX_MAJOR_AXIS_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_max_major_axis_u(
  e: Encounter,
  r: number,
  e_sd: Encounter,
  r_sd: number,
): Cell[][] {
  return uncertain("pcMaxMajorAxis", ["pc", "k"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Maximize the small-radius probability over rotation and scale, with standard deviations.
 * @customfunction PC_MAX_ORIENTATION_SCALE_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_max_orientation_scale_u(
  e: Encounter,
  r: number,
  e_sd: Encounter,
  r_sd: number,
): Cell[][] {
  return uncertain("pcMaxOrientationScale", ["pc", "k"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Approximate collision probability at covariance k^2 C, with its standard deviation.
 * @customfunction PC_SMALL_RADIUS_SCALED_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param k Standard-deviation scale, dimensionless; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @param k_sd Standard deviation of k, same unit as k; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_small_radius_scaled_u(
  e: Encounter,
  r: number,
  k: number,
  e_sd: Encounter,
  r_sd: number,
  k_sd: number,
): Cell[][] {
  return uncertain("pcSmallRadiusScaled", ["pc"], [e, r, k], [e_sd, r_sd, k_sd], ["e", "r", "k"]);
}
/** Find the covariance scales where the probability equals the threshold, with standard deviations.
 * @customfunction PC_DILUTION_SCALES_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param threshold Probability threshold, dimensionless; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @param threshold_sd Standard deviation of threshold, same unit as threshold; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_dilution_scales_u(
  e: Encounter,
  r: number,
  threshold: number,
  e_sd: Encounter,
  r_sd: number,
  threshold_sd: number,
): Cell[][] {
  return uncertain(
    "pcDilutionScales",
    ["0", "1"],
    [e, r, threshold],
    [e_sd, r_sd, threshold_sd],
    ["e", "r", "threshold"],
  );
}
/** Estimate collision probability with the Chan series, with its standard deviation.
 * @customfunction PC_CHAN_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_chan_u(e: Encounter, r: number, e_sd: Encounter, r_sd: number): Cell[][] {
  return uncertain("pcChan", ["pc"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Return standard-normal probability between two bounds, with its standard deviation.
 * @customfunction NORMAL_INTERVAL_U
 * @param lo Lower standard-normal bound; same as the plain function.
 * @param hi Upper standard-normal bound; same as the plain function.
 * @param lo_sd Standard deviation of lo, same unit as lo; an empty cell counts as 0.
 * @param hi_sd Standard deviation of hi, same unit as hi; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function normal_interval_u(lo: number, hi: number, lo_sd: number, hi_sd: number): Cell[][] {
  return uncertain("normalInterval", ["0"], [lo, hi], [lo_sd, hi_sd], ["lo", "hi"]);
}
/** Return standard-normal probability within a half width of the centre, with its standard deviation.
 * @customfunction NORMAL_CENTRED_U
 * @param centre Standard-normal centre; same as the plain function.
 * @param half Standard-normal half width; same as the plain function.
 * @param centre_sd Standard deviation of centre, same unit as centre; an empty cell counts as 0.
 * @param half_sd Standard deviation of half, same unit as half; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function normal_centred_u(
  centre: number,
  half: number,
  centre_sd: number,
  half_sd: number,
): Cell[][] {
  return uncertain(
    "normalCentred",
    ["0"],
    [centre, half],
    [centre_sd, half_sd],
    ["centre", "half"],
  );
}
/** Return standard-normal probability above a threshold, with its standard deviation.
 * @customfunction NORMAL_UPPER_TAIL_U
 * @param x Standard-normal threshold; same as the plain function.
 * @param x_sd Standard deviation of x, same unit as x; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function normal_upper_tail_u(x: number, x_sd: number): Cell[][] {
  return uncertain("normalUpperTail", ["0"], [x], [x_sd], ["x"]);
}
/** Invert a standard-normal upper-tail probability, with its standard deviation.
 * @customfunction NORMAL_UPPER_QUANTILE_U
 * @param q Upper-tail probability; same as the plain function.
 * @param q_sd Standard deviation of q, same unit as q; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function normal_upper_quantile_u(q: number, q_sd: number): Cell[][] {
  return uncertain("normalUpperQuantile", ["0"], [q], [q_sd], ["q"]);
}
/** Invert a standard-normal cumulative probability, with its standard deviation.
 * @customfunction NORMAL_QUANTILE_U
 * @param p Cumulative probability; same as the plain function.
 * @param p_sd Standard deviation of p, same unit as p; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function normal_quantile_u(p: number, p_sd: number): Cell[][] {
  return uncertain("normalQuantile", ["0"], [p], [p_sd], ["p"]);
}
/** Integrate collision probability over the hard-body disk, with its standard deviation.
 * @customfunction PC_FOSTER_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_foster_u(e: Encounter, r: number, e_sd: Encounter, r_sd: number): Cell[][] {
  return uncertain("pcFoster", ["pc"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
/** Return the radial gap between two orbit shells, with its standard deviation.
 * @customfunction APSIS_GAP_U
 * @param a1 First semi-major axis in L; same as the plain function.
 * @param e1 First eccentricity, dimensionless; same as the plain function.
 * @param a2 Second semi-major axis in L; same as the plain function.
 * @param e2 Second eccentricity, dimensionless; same as the plain function.
 * @param a1_sd Standard deviation of a1, same unit as a1; an empty cell counts as 0.
 * @param e1_sd Standard deviation of e1, same unit as e1; an empty cell counts as 0.
 * @param a2_sd Standard deviation of a2, same unit as a2; an empty cell counts as 0.
 * @param e2_sd Standard deviation of e2, same unit as e2; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function apsis_gap_u(
  a1: number,
  e1: number,
  a2: number,
  e2: number,
  a1_sd: number,
  e1_sd: number,
  a2_sd: number,
  e2_sd: number,
): Cell[][] {
  return uncertain(
    "apsisGap",
    ["0"],
    [a1, e1, a2, e2],
    [a1_sd, e1_sd, a2_sd, e2_sd],
    ["a1", "e1", "a2", "e2"],
  );
}
/** Return time inside a screening sphere, with its standard deviation.
 * @customfunction ENCOUNTER_DURATION_U
 * @param miss Miss distance in L; same as the plain function.
 * @param speed Relative speed in L/t; same as the plain function.
 * @param d Screening radius in L; same as the plain function.
 * @param miss_sd Standard deviation of miss, same unit as miss; an empty cell counts as 0.
 * @param speed_sd Standard deviation of speed, same unit as speed; an empty cell counts as 0.
 * @param d_sd Standard deviation of d, same unit as d; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function encounter_duration_u(
  miss: number,
  speed: number,
  d: number,
  miss_sd: number,
  speed_sd: number,
  d_sd: number,
): Cell[][] {
  return uncertain(
    "encounterDuration",
    ["0"],
    [miss, speed, d],
    [miss_sd, speed_sd, d_sd],
    ["miss", "speed", "d"],
  );
}
/** Estimate collision probability with a square of area pi r^2, with its standard deviation.
 * @customfunction PC_EQUAL_AREA_SQUARE_U
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; same as the plain function.
 * @param r Hard-body radius in L; same as the plain function.
 * @param e_sd Standard deviations of xm, zm, sxx, sxz, szz, same units; an empty cell counts as 0.
 * @param r_sd Standard deviation of r, same unit as r; an empty cell counts as 0.
 * @returns One row for each output: value, std_dev, note. The note is empty or a near_limit warning; an unavailable output shows #N/A in the first two cells and the reason in the note.
 */
export function pc_equal_area_square_u(
  e: Encounter,
  r: number,
  e_sd: Encounter,
  r_sd: number,
): Cell[][] {
  return uncertain("pcEqualAreaSquare", ["pc"], [e, r], [e_sd, r_sd], ["e", "r"]);
}
