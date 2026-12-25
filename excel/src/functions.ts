import type { Cov3, Encounter, State, Vec3 } from "../../wasm/js/conjunction.js";
import { call, engine } from "./engine.ts";

/** A range of numbers: rows of cells. */
export type Matrix = readonly (readonly number[])[];

/**
 * Return the covariance eigenvalues and major-axis angle.
 * @customfunction PRINCIPAL_2D
 * @param sxx Variance in L^2; finite and nonnegative.
 * @param sxy Covariance in L^2; finite, sxy^2 <= sxx * syy.
 * @param syy Variance in L^2; finite and nonnegative.
 * @returns One row: var_major (L^2), var_minor (L^2), angle (radians, -pi/2 < angle <= pi/2).
 */
export function principal_2d(sxx: number, sxy: number, syy: number): number[][] {
  return call(() => {
    const p = engine().f64.principal2d(sxx, sxy, syy);
    return [[p.var_major, p.var_minor, p.angle]];
  });
}

/**
 * Return the Mahalanobis miss distance in standard deviations.
 * @customfunction MAHALANOBIS_2D
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @returns Dimensionless distance; zero miss is allowed.
 */
export function mahalanobis_2d(e: Encounter): number {
  return call(() => engine().f64.mahalanobis2d(e));
}

/**
 * Approximate collision probability for a radius small against the standard deviations.
 * @customfunction PC_SMALL_RADIUS
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive, small against the standard deviations.
 * @returns Dimensionless probability approximation; may exceed one.
 */
export function pc_small_radius(e: Encounter, r: number): number {
  return call(() => engine().f64.pcSmallRadius(e, r));
}

/**
 * Maximize the small-radius probability over covariance scales k^2 C.
 * @customfunction PC_MAX_SMALL_RADIUS
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant, nonzero miss.
 * @param r Hard-body radius in L; finite and positive.
 * @returns One row: pc (dimensionless, may exceed one), k (dimensionless standard-deviation scale).
 */
export function pc_max_small_radius(e: Encounter, r: number): number[][] {
  return call(() => {
    const p = engine().f64.pcMaxSmallRadius(e, r);
    return [[p.pc, p.k]];
  });
}

function row(value: Record<string, number | readonly number[]>): number[][] {
  return [Object.values(value).flatMap((v) => (typeof v === "number" ? v : [...v]))];
}
function column(values: readonly number[]): number[][] {
  return values.map((v) => [v]);
}
/** Bound small-radius probability over covariance rotations.
 * @customfunction PC_ORIENTATION_BOUNDS
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @returns Column: minimum, maximum (dimensionless; may exceed one).
 */
export function pc_orientation_bounds(e: Encounter, r: number): number[][] {
  return call(() => column(engine().f64.pcOrientationBounds(e, r)));
}
/** Maximize small-radius probability over the major standard deviation.
 * @customfunction PC_MAX_MAJOR_AXIS
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @returns One row: pc (dimensionless, may exceed one), k (dimensionless major-deviation scale).
 */
export function pc_max_major_axis(e: Encounter, r: number): number[][] {
  return call(() => row(engine().f64.pcMaxMajorAxis(e, r)));
}
/** Maximize small-radius probability over covariance rotation and scale.
 * @customfunction PC_MAX_ORIENTATION_SCALE
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @returns One row: pc (dimensionless, may exceed one), k (dimensionless deviation scale).
 */
export function pc_max_orientation_scale(e: Encounter, r: number): number[][] {
  return call(() => row(engine().f64.pcMaxOrientationScale(e, r)));
}
/** Approximate collision probability at covariance k^2 C.
 * @customfunction PC_SMALL_RADIUS_SCALED
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @param k Standard-deviation scale; dimensionless, finite and positive.
 * @returns Dimensionless probability approximation; may exceed one.
 */
export function pc_small_radius_scaled(e: Encounter, r: number, k: number): number {
  return call(() => engine().f64.pcSmallRadiusScaled(e, r, k));
}
/** Find covariance scales where small-radius probability equals the threshold.
 * @customfunction PC_DILUTION_SCALES
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @param threshold Probability threshold; dimensionless, finite and positive, at most the maximum.
 * @returns Column: k_low, k_high (dimensionless standard-deviation scales).
 */
export function pc_dilution_scales(e: Encounter, r: number, threshold: number): number[][] {
  return call(() => column(engine().f64.pcDilutionScales(e, r, threshold)));
}
/** Estimate collision probability with the equal-area isotropic Chan series.
 * @customfunction PC_CHAN
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @returns Dimensionless probability.
 */
export function pc_chan(e: Encounter, r: number): number {
  return call(() => engine().f64.pcChan(e, r));
}
/** Return standard-normal probability between two bounds.
 * @customfunction NORMAL_INTERVAL
 * @param lo Lower standard-normal bound; dimensionless, not NaN; infinity allowed.
 * @param hi Upper standard-normal bound; dimensionless, not NaN, hi >= lo; infinity allowed.
 * @returns Dimensionless probability.
 */
export function normal_interval(lo: number, hi: number): number {
  return call(() => engine().f64.normalInterval(lo, hi));
}
/** Return standard-normal probability within a half width of the centre.
 * @customfunction NORMAL_CENTRED
 * @param centre Standard-normal centre; dimensionless and finite.
 * @param half Standard-normal half width; dimensionless, finite and nonnegative.
 * @returns Dimensionless probability.
 */
export function normal_centred(centre: number, half: number): number {
  return call(() => engine().f64.normalCentred(centre, half));
}
/** Return standard-normal probability above a threshold.
 * @customfunction NORMAL_UPPER_TAIL
 * @param x Standard-normal threshold; dimensionless, not NaN; infinity allowed.
 * @returns Dimensionless probability.
 */
export function normal_upper_tail(x: number): number {
  return call(() => engine().f64.normalUpperTail(x));
}
/** Invert a standard-normal upper-tail probability.
 * @customfunction NORMAL_UPPER_QUANTILE
 * @param q Upper-tail probability; dimensionless, 0 < q < 1.
 * @returns Dimensionless standard-normal threshold.
 */
export function normal_upper_quantile(q: number): number {
  return call(() => engine().f64.normalUpperQuantile(q));
}
/** Invert a standard-normal cumulative probability.
 * @customfunction NORMAL_QUANTILE
 * @param p Cumulative probability; dimensionless, 0 < p < 1.
 * @returns Dimensionless standard-normal quantile.
 */
export function normal_quantile(p: number): number {
  return call(() => engine().f64.normalQuantile(p));
}
/** Integrate collision probability over the hard-body disk.
 * @customfunction PC_FOSTER
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @returns Dimensionless probability.
 */
export function pc_foster(e: Encounter, r: number): number {
  return call(() => engine().f64.pcFoster(e, r));
}
/** Return the radial gap between two elliptic orbit shells.
 * @customfunction APSIS_GAP
 * @param a1 First semi-major axis in L; finite and positive.
 * @param e1 First eccentricity; dimensionless, finite, 0 <= e1 < 1.
 * @param a2 Second semi-major axis in L; finite and positive.
 * @param e2 Second eccentricity; dimensionless, finite, 0 <= e2 < 1.
 * @returns Gap in L; positive means disjoint shells.
 */
export function apsis_gap(a1: number, e1: number, a2: number, e2: number): number {
  return call(() => engine().f64.apsisGap(a1, e1, a2, e2));
}
/** Return time inside a screening sphere along a straight relative path.
 * @customfunction ENCOUNTER_DURATION
 * @param miss Miss distance in L; finite and nonnegative.
 * @param speed Relative speed in L/t; finite and positive.
 * @param d Screening radius in L; finite and positive.
 * @returns Duration in t; zero for a tangent or outside path.
 */
export function encounter_duration(miss: number, speed: number, d: number): number {
  return call(() => engine().f64.encounterDuration(miss, speed, d));
}
/** Return ordered entry and exit times for a screening ellipsoid.
 * @customfunction ELLIPSOID_ENTRY_EXIT
 * @param dr Relative position x, y, z in L; finite.
 * @param dv Relative velocity x, y, z in L/t; finite and nonzero.
 * @param axes Ellipsoid semi-axes x, y, z in L; finite and positive.
 * @returns Column: entry, exit in t; negative times and tangency allowed.
 */
export function ellipsoid_entry_exit(dr: Vec3, dv: Vec3, axes: Vec3): number[][] {
  return call(() => column(engine().f64.ellipsoidEntryExit(dr, dv, axes)));
}
/** Return time inside a screening ellipsoid along a straight relative path.
 * @customfunction ELLIPSOID_DURATION
 * @param dr Relative position x, y, z in L; finite.
 * @param dv Relative velocity x, y, z in L/t; finite and nonzero.
 * @param axes Ellipsoid semi-axes x, y, z in L; finite and positive.
 * @returns Duration in t; zero for a miss or tangency.
 */
export function ellipsoid_duration(dr: Vec3, dv: Vec3, axes: Vec3): number {
  return call(() => engine().f64.ellipsoidDuration(dr, dv, axes));
}
/** Estimate collision probability with a square of area pi r^2.
 * @customfunction PC_EQUAL_AREA_SQUARE
 * @param e Encounter: xm, zm in L; sxx, sxz, szz in L^2; finite, positive variances and determinant.
 * @param r Hard-body radius in L; finite and positive.
 * @returns Dimensionless probability.
 */
export function pc_equal_area_square(e: Encounter, r: number): number {
  return call(() => engine().f64.pcEqualAreaSquare(e, r));
}
/** Return closest approach for linear relative motion with distinct velocities.
 * @customfunction CLOSEST_APPROACH
 * @param s1 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param s2 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @returns One row: t (t, may be negative), miss (L), speed (L/t).
 */
export function closest_approach(s1: State, s2: State): number[][] {
  return call(() => row(engine().f64.closestApproach(s1, s2)));
}
/** Return encounter axes for states with distinct velocities; zero miss allowed.
 * @customfunction ENCOUNTER_FRAME
 * @param s1 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param s2 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @returns One row: x_x, x_y, x_z, y_x, y_y, y_z, z_x, z_y, z_z (dimensionless).
 */
export function encounter_frame(s1: State, s2: State): number[][] {
  return call(() => row(engine().f64.encounterFrame(s1, s2)));
}
/** Return RTN axes; position and angular momentum must be nonzero.
 * @customfunction RTN_FRAME
 * @param s State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @returns One row: x_x, x_y, x_z, y_x, y_y, y_z, z_x, z_y, z_z (dimensionless).
 */
export function rtn_frame(s: State): number[][] {
  return call(() => row(engine().f64.rtnFrame(s)));
}
/** Rotate an RTN covariance into inertial axes; RTN frame must exist.
 * @customfunction COV_RTN_TO_INERTIAL
 * @param s State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param c Covariance: xx, xy, xz, yy, yz, zz in L^2; finite, nonnegative variances and principal minors.
 * @returns One row: xx, xy, xz, yy, yz, zz in L^2.
 */
export function cov_rtn_to_inertial(s: State, c: Cov3): number[][] {
  return call(() => row(engine().f64.covRtnToInertial(s, c)));
}
/** Rotate an inertial covariance into RTN axes; RTN frame must exist.
 * @customfunction COV_INERTIAL_TO_RTN
 * @param s State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param c Covariance: xx, xy, xz, yy, yz, zz in L^2; finite, nonnegative variances and principal minors.
 * @returns One row: xx, xy, xz, yy, yz, zz in L^2.
 */
export function cov_inertial_to_rtn(s: State, c: Cov3): number[][] {
  return call(() => row(engine().f64.covInertialToRtn(s, c)));
}
/** Project independent RTN covariances; RTN frames and distinct velocities required.
 * @customfunction ENCOUNTER_PLANE_RTN
 * @param s1 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param s2 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param c1_rtn Covariance: xx, xy, xz, yy, yz, zz in L^2; finite, nonnegative variances and principal minors. On the corresponding RTN axes.
 * @param c2_rtn Covariance: xx, xy, xz, yy, yz, zz in L^2; finite, nonnegative variances and principal minors. On the corresponding RTN axes.
 * @returns One row: xm, zm in L; sxx, sxz, szz in L^2.
 */
export function encounter_plane_rtn(s1: State, s2: State, c1_rtn: Cov3, c2_rtn: Cov3): number[][] {
  return call(() => row(engine().f64.encounterPlaneRtn(s1, s2, c1_rtn, c2_rtn)));
}
/** Project relative state onto object 1 RTN axes; its RTN frame must exist.
 * @customfunction RELATIVE_STATE_RTN
 * @param s1 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param s2 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @returns One row: r_x, r_y, r_z in L; v_x, v_y, v_z in L/t; no rotating-frame correction.
 */
export function relative_state_rtn(s1: State, s2: State): number[][] {
  return call(() => row(engine().f64.relativeStateRtn(s1, s2)));
}
/** Project closest-approach miss onto object 1 RTN axes; distinct velocities required.
 * @customfunction MISS_VECTOR_RTN
 * @param s1 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param s2 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @returns Column: x, y, z in L on the epoch RTN frame.
 */
export function miss_vector_rtn(s1: State, s2: State): number[][] {
  return call(() => column(engine().f64.missVectorRtn(s1, s2)));
}
/** Project independent inertial covariances for states with distinct velocities.
 * @customfunction ENCOUNTER_PLANE
 * @param s1 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param s2 State: r in L, v in L/t; finite, same epoch and inertial axes.
 * @param c1 Covariance: xx, xy, xz, yy, yz, zz in L^2; finite, nonnegative variances and principal minors.
 * @param c2 Covariance: xx, xy, xz, yy, yz, zz in L^2; finite, nonnegative variances and principal minors.
 * @returns One row: xm, zm in L; sxx, sxz, szz in L^2.
 */
export function encounter_plane(s1: State, s2: State, c1: Cov3, c2: Cov3): number[][] {
  return call(() => row(engine().f64.encounterPlane(s1, s2, c1, c2)));
}
/** Estimate the collision probability by counting hits among caller-supplied standard normal draws.
 * @customfunction PC_MONTE_CARLO
 * @param relative State: r in L, v in L/t; finite mean relative state.
 * @param covariance Matrix: 36 numbers, 6 by 6 row-major, order rx ry rz vx vy vz, in L^2, L^2/t, L^2/t^2; finite, symmetric, positive semi-definite.
 * @param r Hard-body radius in L; finite and positive.
 * @param alpha Total error level of the confidence interval, dimensionless, between 0 and 1.
 * @param normals Matrix: dimensionless standard normal draws, six per sample, read row by row; finite, not empty.
 * @returns One row: hits (count), samples (count), pc (dimensionless), lo and hi (dimensionless confidence bounds in 0 to 1).
 */
export function pc_monte_carlo(
  relative: State,
  covariance: Matrix,
  r: number,
  alpha: number,
  normals: Matrix,
): number[][] {
  return call(() =>
    row(engine().f64.pcMonteCarlo(relative, covariance.flat(), r, alpha, normals.flat())),
  );
}
/** Return the distance between two positions in standard deviations, in three dimensions.
 * @customfunction MAHALANOBIS_3D
 * @param r1 Position of object 1: x, y, z in L; finite.
 * @param r2 Position of object 2: x, y, z in L; finite.
 * @param c1 Covariance of object 1: xx, xy, xz, yy, yz, zz in L^2; finite.
 * @param c2 Covariance of object 2: xx, xy, xz, yy, yz, zz in L^2; finite; the sum of c1 and c2 must be positive definite.
 * @returns Dimensionless distance in standard deviations.
 */
export function mahalanobis_3d(r1: Vec3, r2: Vec3, c1: Cov3, c2: Cov3): number {
  return call(() => engine().f64.mahalanobis3d(r1, r2, c1, c2));
}
/** Return the distance of one relative position in standard deviations of one combined covariance.
 * @customfunction MAHALANOBIS_3D_COMBINED
 * @param r Relative position: x, y, z in L; finite.
 * @param c Combined covariance: xx, xy, xz, yy, yz, zz in L^2; finite and positive definite.
 * @returns Dimensionless distance in standard deviations.
 */
export function mahalanobis_3d_combined(r: Vec3, c: Cov3): number {
  return call(() => engine().f64.mahalanobis3dCombined(r, c));
}
/** Return the chance that a normal error in three dimensions is at least d standard deviations long.
 * @customfunction MAHALANOBIS_3D_TAIL
 * @param d Distance in standard deviations; dimensionless, finite and at least 0.
 * @returns Dimensionless probability from 0 to 1. It is not a collision probability.
 */
export function mahalanobis_3d_tail(d: number): number {
  return call(() => engine().f64.mahalanobis3dTail(d));
}
