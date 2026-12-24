// Declarations of wasm/js/conjunction.js (hand-written).

export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NO_CONVERGENCE: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  UNAVAILABLE: 7;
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

/** A measured number: nominal value and standard deviation in the unit of the input. */
export type Measured = Readonly<{ value: number; stdDev: number }>;
/** A plain number is exact; a record is independent of the other records. */
export type Input = number | Measured;
export type EncounterInput = { xm: Input; zm: Input; sxx: Input; sxz: Input; szz: Input };
export type UncertainWarning = Readonly<{ kind: 'near_limit'; output: string; input: string }>;
export type UncertainUnavailable = Readonly<{ output: string; input: string; reason: string }>;
/** Result of a call with records: value and stdDev in the shape of the plain result, and the gradient. */
export type UncertainResult<V, G> = Readonly<{
  value: V;
  stdDev: V;
  gradient: G;
  inputs: readonly string[];
  warnings: readonly UncertainWarning[];
  unavailable: readonly UncertainUnavailable[];
}>;

export interface Functions {
  /** Call by module name with flat or nested arguments; return raw result values. */
  call(name: string, args: ArrayLike<unknown>): number[];
  /**
   * Uncertain call by module name (f64 only): values, standard deviations and an optional row-major
   * correlation matrix. The raw list holds, for each output, value, std_dev, note kind, note position
   * and the gradient.
   */
  callUncertain(name: string, values: readonly number[], devs: readonly number[], correlation?: readonly number[]): number[];
  closestApproach(s1: State, s2: State): Approach;
  encounterFrame(s1: State, s2: State): Frame;
  rtnFrame(s: State): Frame;
  covRtnToInertial(s: State, c: Cov3): CovResult;
  covInertialToRtn(s: State, c: Cov3): CovResult;
  encounterPlane(s1: State, s2: State, c1: Cov3, c2: Cov3): EncounterResult;
  principal2d(sxx: number, sxy: number, syy: number): Principal2;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  principal2d(sxx: Input, sxy: Input, syy: Input): UncertainResult<Readonly<{ var_major: number | null; var_minor: number | null; angle: number | null }>, Readonly<{ var_major: readonly number[] | null; var_minor: readonly number[] | null; angle: readonly number[] | null }>>;
  mahalanobis2d(e: Encounter): number;
  pcSmallRadius(e: Encounter, r: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcSmallRadius(e: EncounterInput, r: Input): UncertainResult<number, readonly number[]>;
  normalInterval(lo: number, hi: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  normalInterval(lo: Input, hi: Input): UncertainResult<number, readonly number[]>;
  normalCentred(centre: number, half: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  normalCentred(centre: Input, half: Input): UncertainResult<number, readonly number[]>;
  pcFoster(e: Encounter, r: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcFoster(e: EncounterInput, r: Input): UncertainResult<number, readonly number[]>;
  pcChan(e: Encounter, r: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcChan(e: EncounterInput, r: Input): UncertainResult<number, readonly number[]>;
  pcEqualAreaSquare(e: Encounter, r: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcEqualAreaSquare(e: EncounterInput, r: Input): UncertainResult<number, readonly number[]>;
  pcMaxSmallRadius(e: Encounter, r: number): PcMax;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcMaxSmallRadius(e: EncounterInput, r: Input): UncertainResult<Readonly<{ pc: number | null; k: number | null }>, Readonly<{ pc: readonly number[] | null; k: readonly number[] | null }>>;
  apsisGap(a1: number, e1: number, a2: number, e2: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  apsisGap(a1: Input, e1: Input, a2: Input, e2: Input): UncertainResult<number, readonly number[]>;
  encounterDuration(miss: number, speed: number, d: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  encounterDuration(miss: Input, speed: Input, d: Input): UncertainResult<number, readonly number[]>;
  pcOrientationBounds(e: Encounter, r: number): readonly number[];
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcOrientationBounds(e: EncounterInput, r: Input): UncertainResult<readonly (number | null)[], readonly (readonly number[] | null)[]>;
  pcMaxMajorAxis(e: Encounter, r: number): PcMax;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcMaxMajorAxis(e: EncounterInput, r: Input): UncertainResult<Readonly<{ pc: number | null; k: number | null }>, Readonly<{ pc: readonly number[] | null; k: readonly number[] | null }>>;
  pcMaxOrientationScale(e: Encounter, r: number): PcMax;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcMaxOrientationScale(e: EncounterInput, r: Input): UncertainResult<Readonly<{ pc: number | null; k: number | null }>, Readonly<{ pc: readonly number[] | null; k: readonly number[] | null }>>;
  pcSmallRadiusScaled(e: Encounter, r: number, k: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcSmallRadiusScaled(e: EncounterInput, r: Input, k: Input): UncertainResult<number, readonly number[]>;
  pcDilutionScales(e: Encounter, r: number, threshold: number): readonly number[];
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  pcDilutionScales(e: EncounterInput, r: Input, threshold: Input): UncertainResult<readonly (number | null)[], readonly (readonly number[] | null)[]>;
  normalUpperTail(x: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  normalUpperTail(x: Input): UncertainResult<number, readonly number[]>;
  normalUpperQuantile(q: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  normalUpperQuantile(q: Input): UncertainResult<number, readonly number[]>;
  normalQuantile(p: number): number;
  /** Uncertain form: records `{ value, stdDev }` mixed with numbers (exact). */
  normalQuantile(p: Input): UncertainResult<number, readonly number[]>;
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
