// Declarations of wasm/js/conjunction.js (hand-written).

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NO_CONVERGENCE: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  BAD_CALL: 100;
}>;

export class ConjunctionError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  /** Full status code, including the position of the input. */
  status: number;
  /** Status name, for example `invalid_input` or `bad_call`. */
  code: string;
  /** Name of the input in the detail struct, or an empty string. */
  input: string;
  reason: string;
}

export type Vec3 = readonly [number, number, number];
export type State = { r: Vec3; v: Vec3 };
export type Cov3 = { xx: number; xy: number; xz: number; yy: number; yz: number; zz: number };
export type Encounter = { xm: number; zm: number; sxx: number; sxz: number; szz: number };
export type Approach = Readonly<{ t: number; miss: number; speed: number }>;
export type Frame = Readonly<{ x: Vec3; y: Vec3; z: Vec3 }>;
export type Principal2 = Readonly<{ var_major: number; var_minor: number; angle: number }>;
export type PcMax = Readonly<{ pc: number; k: number }>;
export type MonteCarlo = Readonly<{ hits: number; samples: number; pc: number; lo: number; hi: number }>;
export type StateResult = Readonly<{ r: Vec3; v: Vec3 }>;
export type CovResult = Readonly<Cov3>;
export type EncounterResult = Readonly<Encounter>;

export interface Functions {
  /** Call by module name with flat or nested arguments; return raw result values. */
  call(name: string, args: ArrayLike<unknown>): number[];
  closestApproach(s1: State, s2: State): Approach;
  encounterFrame(s1: State, s2: State): Frame;
  rtnFrame(s: State): Frame;
  covRtnToInertial(s: State, c: Cov3): CovResult;
  covInertialToRtn(s: State, c: Cov3): CovResult;
  encounterPlane(s1: State, s2: State, c1: Cov3, c2: Cov3): EncounterResult;
  principal2d(sxx: number, sxy: number, syy: number): Principal2;
  mahalanobis2d(e: Encounter): number;
  pcSmallRadius(e: Encounter, r: number): number;
  normalInterval(lo: number, hi: number): number;
  normalCentred(centre: number, half: number): number;
  pcFoster(e: Encounter, r: number): number;
  pcChan(e: Encounter, r: number): number;
  pcEqualAreaSquare(e: Encounter, r: number): number;
  pcMaxSmallRadius(e: Encounter, r: number): PcMax;
  apsisGap(a1: number, e1: number, a2: number, e2: number): number;
  encounterDuration(miss: number, speed: number, d: number): number;
  pcOrientationBounds(e: Encounter, r: number): readonly number[];
  pcMaxMajorAxis(e: Encounter, r: number): PcMax;
  pcMaxOrientationScale(e: Encounter, r: number): PcMax;
  pcSmallRadiusScaled(e: Encounter, r: number, k: number): number;
  pcDilutionScales(e: Encounter, r: number, threshold: number): readonly number[];
  normalUpperTail(x: number): number;
  normalUpperQuantile(q: number): number;
  normalQuantile(p: number): number;
  ellipsoidEntryExit(dr: Vec3, dv: Vec3, axes: Vec3): readonly number[];
  ellipsoidDuration(dr: Vec3, dv: Vec3, axes: Vec3): number;
  encounterPlaneRtn(s1: State, s2: State, c1Rtn: Cov3, c2Rtn: Cov3): EncounterResult;
  relativeStateRtn(s1: State, s2: State): StateResult;
  missVectorRtn(s1: State, s2: State): readonly number[];
  pcMonteCarlo(relative: State, covariance: readonly number[], r: number, alpha: number, normals: readonly number[]): MonteCarlo;
}

export type Precision = Functions;

export interface Module {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/**
 * Load the module. With no argument, load `conjunction.wasm` of the npm package
 * (next to `conjunction.js`): in Node from the file system, in a browser with fetch.
 */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
