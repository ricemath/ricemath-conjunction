import type { Encounter } from "../../wasm/js/conjunction.js";
import { call, engine } from "./engine.ts";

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
