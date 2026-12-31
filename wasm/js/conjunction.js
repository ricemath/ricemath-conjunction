// JavaScript wrapper of the conjunction WebAssembly module. It computes nothing: every number comes
// from the module. ES module for Node 22 and browsers; numeric calls use no network.

/** Status kinds of the C library, and the code of a wrong call of the module. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NO_CONVERGENCE: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
  UNAVAILABLE: 7,
  BAD_CALL: 100,
});

/** The error of a call that gives a status other than 0. */
export class ConjunctionError extends Error {
  /**
   * @param {number} status full status code
   * @param {string} code status name
   * @param {string} input name of the input in the detail struct, or empty
   * @param {string} reason reason text
   */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'ConjunctionError';
    /** @type {number} */
    this.status = status;
    /** @type {string} */
    this.code = code;
    /** @type {string} */
    this.input = input;
    /** @type {string} */
    this.reason = reason;
  }
}

import { installNumberForms } from './number-forms.js';

// Field order of a record argument and of a result struct (the order of the Rust struct).
/** @type {Record<string, string[]>} */
const FIELDS = {
  state: ['r', 'v'],
  cov: ['xx', 'xy', 'xz', 'yy', 'yz', 'zz'],
  enc: ['xm', 'zm', 'sxx', 'sxz', 'szz'],
  approach: ['t', 'miss', 'speed'],
  principal: ['var_major', 'var_minor', 'angle'],
  pcmax: ['pc', 'k'],
  frame: ['x', 'y', 'z'],
  montecarlo: ['hits', 'samples', 'pc', 'lo', 'hi'],
};
// Fields that hold a 3-vector instead of one number.
const VECTOR = new Set(['state', 'frame']);

// One row per function: member, function name, argument names, result kind. 'value' is a number and 'list'
// an array; any other kind is a frozen object. A number is found by the name in `functionNames`.
/** @type {Array<[string, string, string[], string]>} */
const TABLE = [
  ['closestApproach', 'closest_approach', ['s1', 's2'], 'approach'],
  ['encounterFrame', 'encounter_frame', ['s1', 's2'], 'frame'],
  ['rtnFrame', 'rtn_frame', ['s'], 'frame'],
  ['covRtnToInertial', 'cov_rtn_to_inertial', ['s', 'c'], 'cov'],
  ['covInertialToRtn', 'cov_inertial_to_rtn', ['s', 'c'], 'cov'],
  ['encounterPlane', 'encounter_plane', ['s1', 's2', 'c1', 'c2'], 'enc'],
  ['principal2d', 'principal_2d', ['sxx', 'sxy', 'syy'], 'principal'],
  ['mahalanobis2d', 'mahalanobis_2d', ['e'], 'value'],
  ['pcSmallRadius', 'pc_small_radius', ['e', 'r'], 'value'],
  ['normalInterval', 'normal_interval', ['lo', 'hi'], 'value'],
  ['normalCentred', 'normal_centred', ['centre', 'half'], 'value'],
  ['pcFoster', 'pc_foster', ['e', 'r'], 'value'],
  ['pcChan', 'pc_chan', ['e', 'r'], 'value'],
  ['pcEqualAreaSquare', 'pc_equal_area_square', ['e', 'r'], 'value'],
  ['pcMaxSmallRadius', 'pc_max_small_radius', ['e', 'r'], 'pcmax'],
  ['apsisGap', 'apsis_gap', ['a1', 'e1', 'a2', 'e2'], 'value'],
  ['encounterDuration', 'encounter_duration', ['miss', 'speed', 'd'], 'value'],
  ['pcOrientationBounds', 'pc_orientation_bounds', ['e', 'r'], 'list'],
  ['pcMaxMajorAxis', 'pc_max_major_axis', ['e', 'r'], 'pcmax'],
  ['pcMaxOrientationScale', 'pc_max_orientation_scale', ['e', 'r'], 'pcmax'],
  ['pcSmallRadiusScaled', 'pc_small_radius_scaled', ['e', 'r', 'k'], 'value'],
  ['pcDilutionScales', 'pc_dilution_scales', ['e', 'r', 'threshold'], 'list'],
  ['normalUpperTail', 'normal_upper_tail', ['x'], 'value'],
  ['normalUpperQuantile', 'normal_upper_quantile', ['q'], 'value'],
  ['normalQuantile', 'normal_quantile', ['p'], 'value'],
  ['ellipsoidEntryExit', 'ellipsoid_entry_exit', ['dr', 'dv', 'axes'], 'list'],
  ['ellipsoidDuration', 'ellipsoid_duration', ['dr', 'dv', 'axes'], 'value'],
  ['encounterPlaneRtn', 'encounter_plane_rtn', ['s1', 's2', 'c1_rtn', 'c2_rtn'], 'enc'],
  ['relativeStateRtn', 'relative_state_rtn', ['s1', 's2'], 'state'],
  ['missVectorRtn', 'miss_vector_rtn', ['s1', 's2'], 'list'],
  ['pcMonteCarlo', 'pc_monte_carlo', ['relative', 'covariance', 'r', 'alpha', 'normals'], 'montecarlo'],
  ['mahalanobis3d', 'mahalanobis_3d', ['r1', 'r2', 'c1', 'c2'], 'value'],
  ['mahalanobis3dCombined', 'mahalanobis_3d_combined', ['r', 'c'], 'value'],
  ['mahalanobis3dTail', 'mahalanobis_3d_tail', ['d'], 'value'],
];

/**
 * Flatten one argument: a number, a list (nested lists allowed) or a record object.
 * @param {any} x
 * @param {number[]} out
 */
function flatten(x, out) {
  if (typeof x === 'number') {
    out.push(x);
  } else if (Array.isArray(x) || ArrayBuffer.isView(x)) {
    if (x instanceof DataView) throw new TypeError('argument must contain numbers');
    for (const y of /** @type {Iterable<unknown>} */ (x)) flatten(y, out);
  } else if (x !== null && typeof x === 'object') {
    const keys = Object.keys(x);
    const kind = Object.keys(FIELDS).find((k) => FIELDS[k].every((f) => keys.includes(f)));
    if (kind === undefined) throw new TypeError('unknown record argument');
    for (const f of FIELDS[kind]) flatten(x[f], out);
  } else {
    throw new TypeError('argument must be a number, a list or a record');
  }
}

/**
 * @param {string} kind
 * @param {number[]} v
 */
function shape(kind, v) {
  if (kind === 'value') return v[0];
  if (kind === 'list') return Object.freeze(v);
  /** @type {Record<string, number | readonly number[]>} */
  const out = {};
  const n = VECTOR.has(kind) ? 3 : 1;
  FIELDS[kind].forEach((f, i) => {
    out[f] = n === 1 ? v[i] : Object.freeze(v.slice(i * n, i * n + n));
  });
  return Object.freeze(out);
}

// Uncertain forms: the members whose function has a core propagation, with the result fields.
// The 'e' argument is the encounter record; every other argument is one number.
/** @type {Record<string, string[] | number>} */
const UNCERTAIN = {
  principal2d: FIELDS.principal, pcSmallRadius: 1, normalInterval: 1, normalCentred: 1, pcFoster: 1,
  pcChan: 1, pcEqualAreaSquare: 1, pcMaxSmallRadius: FIELDS.pcmax, apsisGap: 1, encounterDuration: 1,
  pcOrientationBounds: 2, pcMaxMajorAxis: FIELDS.pcmax, pcMaxOrientationScale: FIELDS.pcmax,
  pcSmallRadiusScaled: 1, pcDilutionScales: 2, normalUpperTail: 1, normalUpperQuantile: 1, normalQuantile: 1,
  // Geometry: a number n is a list of n outputs (the frames are the nine numbers x, y, z in order).
  closestApproach: FIELDS.approach, encounterFrame: 9, rtnFrame: 9, covRtnToInertial: FIELDS.cov,
  covInertialToRtn: FIELDS.cov, encounterPlane: FIELDS.enc, encounterPlaneRtn: FIELDS.enc, relativeStateRtn: 6,
  missVectorRtn: 3, mahalanobis2d: 1, ellipsoidEntryExit: 2, ellipsoidDuration: 1,
};
// Record arguments of the geometry functions, by argument name: a state, a covariance or a 3-list.
/** @type {Record<string, string>} */
const RECORD = {
  s: 'state', s1: 'state', s2: 'state', c: 'cov', c1: 'cov', c2: 'cov', c1_rtn: 'cov', c2_rtn: 'cov',
  dr: 'list3', dv: 'list3', axes: 'list3',
};

/** @param {any} x */
const isMeasured = (x) =>
  x !== null && typeof x === 'object' && !Array.isArray(x) && 'value' in x && 'stdDev' in x;
/** RiceMath Uncertain objects carry correlations that a record cannot hold.
 * @param {any} x */
const isUncertain = (x) =>
  x !== null && typeof x === 'object' && !isMeasured(x) && x.constructor?.name === 'Uncertain';
/** @param {any} x */
const hasMeasured = (x) =>
  isMeasured(x) || (x !== null && typeof x === 'object' && Object.values(x).some(hasMeasured));

/**
 * Split the arguments of a call into names, values and deviations (plain numbers are exact).
 * @param {string} member
 * @param {string[]} names
 * @param {any[]} args
 */
function leaves(member, names, args) {
  /** @type {string[]} */
  const labels = [];
  /** @type {number[]} */
  const values = [];
  /** @type {number[]} */
  const devs = [];
  /** @param {string} label @param {any} x */
  const leaf = (label, x) => {
    if (isUncertain(x)) {
      throw new ConjunctionError(STATUS.INVALID_INPUT, 'invalid_input', label,
        'an Uncertain object would lose its correlations: pass { value, stdDev } records and use the gradient');
    }
    labels.push(label);
    if (typeof x === 'number') {
      values.push(x);
      devs.push(0);
    } else if (isMeasured(x) && typeof x.value === 'number' && typeof x.stdDev === 'number') {
      values.push(x.value);
      devs.push(x.stdDev);
    } else {
      throw new TypeError(`${member}: argument ${label} must be a number or a { value, stdDev } record`);
    }
  };
  names.forEach((name, i) => {
    const x = args[i];
    const kind = RECORD[name];
    if (kind !== undefined) {
      if (x === null || typeof x !== 'object') throw new TypeError(`${member}: ${name} must be a record or a list`);
      if (kind === 'state') {
        for (const k of FIELDS.state) for (let j = 0; j < 3; j++) leaf(`${name}.${k}[${j}]`, x[k]?.[j]);
      } else if (kind === 'cov') {
        for (const f of FIELDS.cov) leaf(`${name}.${f}`, x[f]);
      } else {
        for (let j = 0; j < 3; j++) leaf(`${name}[${j}]`, x[j]);
      }
    } else if (name === 'e') {
      if (x === null || typeof x !== 'object') throw new TypeError(`${member}: e must be a record`);
      if (isUncertain(x)) leaf('e', x);
      for (const f of FIELDS.enc) leaf(f, x[f]);
    } else {
      leaf(name, x);
    }
  });
  return { labels, values, devs };
}

/** File name of the module in the npm package, next to this file. */
const PACKAGED_WASM = 'conjunction.wasm';

/**
 * Read the module packaged next to this file: in Node from the file system, in a browser with fetch.
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(PACKAGED_WASM, import.meta.url);
  if (url.protocol === 'file:') {
    // Non-literal specifiers: a browser bundle does not resolve the Node modules.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return readFile(fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module and give the functions of both precisions. With no argument, load the
 * .wasm file of the npm package.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const module = source instanceof WebAssembly.Module ? source : await WebAssembly.compile(/** @type {BufferSource} */ (source));
  const instance = await WebAssembly.instantiate(module, {});
  const x = /** @type {any} */ (instance.exports);
  // The memory can grow in a call: make a new view each time.
  /** @param {number} ptr @param {number} [len] */
  const bytes = (ptr, len) => new Uint8Array(x.memory.buffer, ptr, len);
  /** @param {Uint8Array} b */
  const decode = (b) => {
    const end = b.indexOf(0);
    return new TextDecoder().decode(end < 0 ? b : b.subarray(0, end));
  };
  /** @param {number} ptr */
  const text = (ptr) => decode(bytes(ptr));
  const count = x.rm_conjunction_wasm_function_count();
  const functionNames = Object.freeze(
    Array.from({ length: count }, (_, i) => text(x.rm_conjunction_wasm_function_name(i))),
  );
  const version = text(x.rm_conjunction_wasm_version());

  // The detail struct has the layout of the C library: `field` at 48 (32 bytes), `reason` at 80 (128).
  /** @param {number} status */
  const fail = (status) => {
    const at = x.rm_conjunction_wasm_error_ptr();
    const name = text(x.rm_conjunction_wasm_status_name(status));
    return new ConjunctionError(status, name, decode(bytes(at + 48, 32)), decode(bytes(at + 80, 128)));
  };

  /** @param {string} entry */
  const precision = (entry) => {
    /** @param {string} name @param {ArrayLike<unknown>} args */
    const call = (name, args) => {
      const n = functionNames.indexOf(name);
      if (n < 0) {
        // No call of the module: the error has the code of a wrong call.
        throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name');
      }
      /** @type {number[]} */
      const flat = [];
      flatten(Array.from(args), flat);
      const ptr = x.rm_conjunction_wasm_args(flat.length);
      if (ptr === 0) {
        throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'argument list too long');
      }
      new Float64Array(x.memory.buffer, ptr, flat.length).set(flat);
      const status = x[entry](n);
      if (status !== 0) throw fail(status);
      const len = x.rm_conjunction_wasm_result_len();
      const resultPtr = x.rm_conjunction_wasm_result_ptr();
      return Array.from(new Float64Array(x.memory.buffer, resultPtr, len));
    };
    /**
     * Uncertain call by module name: values, deviations and an optional row-major correlation matrix.
     * Returns the raw list: per output field value, stdDev, note kind, note position, gradient.
     * @param {string} name @param {number[]} values @param {number[]} devs @param {number[]} [correlation]
     */
    const callUncertain = (name, values, devs, correlation) => {
      const n = functionNames.indexOf(name);
      if (n < 0) throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name');
      if (entry !== 'rm_conjunction_wasm_call') {
        throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'uncertain calls need the f64 precision');
      }
      const flat = [...values, ...devs, ...(correlation ?? [])];
      const ptr = x.rm_conjunction_wasm_args(flat.length);
      if (ptr === 0) throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'argument list too long');
      new Float64Array(x.memory.buffer, ptr, flat.length).set(flat);
      const status = x.rm_conjunction_wasm_call_u(n);
      if (status !== 0) throw fail(status);
      const len = x.rm_conjunction_wasm_result_len();
      return Array.from(new Float64Array(x.memory.buffer, x.rm_conjunction_wasm_result_ptr(), len));
    };
    /**
     * @param {string} member @param {string} fname @param {string[]} names @param {any[]} values
     */
    const measured = (member, fname, names, values) => {
      const spec = UNCERTAIN[member];
      if (spec === undefined) throw new TypeError(`${member} does not take { value, stdDev } records`);
      const { labels, values: v, devs } = leaves(member, names, values);
      const raw = callUncertain(fname, v, devs);
      const stride = 4 + labels.length;
      const fields = Array.isArray(spec) ? spec : Array.from({ length: spec }, (_, k) => String(k));
      /** @type {any[]} */ const warnings = [];
      /** @type {unknown[]} */ const unavailable = [];
      /** @type {Record<string, any>} */ const value = {};
      /** @type {Record<string, any>} */ const stdDev = {};
      /** @type {Record<string, any>} */ const gradient = {};
      fields.forEach((f, k) => {
        const row = raw.slice(k * stride, (k + 1) * stride);
        const input = row[3] > 0 ? (labels[row[3] - 1] ?? '') : '';
        if (row[2] === 2) {
          value[f] = null;
          stdDev[f] = null;
          gradient[f] = null;
          unavailable.push(Object.freeze({ output: f, input, reason: input ? `unavailable: input ${input}` : 'unavailable: no single linear uncertainty' }));
        } else {
          value[f] = row[0];
          stdDev[f] = row[1];
          gradient[f] = Object.freeze(row.slice(4));
          if (row[2] === 1) warnings.push(Object.freeze({ kind: 'near_limit', output: f, input }));
        }
      });
      for (const w of warnings) console.warn(`${member}: near_limit: input ${w.input || 'unknown'}`);
      const one = spec === 1;
      const list = typeof spec === 'number' && spec > 1;
      /** @param {Record<string, any>} r */
      const pick = (r) => (one ? r[0] : list ? Object.freeze(fields.map((k) => r[k])) : Object.freeze(r));
      return Object.freeze({
        value: pick(value),
        stdDev: pick(stdDev),
        gradient: pick(gradient),
        inputs: Object.freeze(labels),
        warnings: Object.freeze(warnings),
        unavailable: Object.freeze(unavailable),
      });
    };
    /** @type {Record<string, (...args: any[]) => any>} */
    const api = { call };
    for (const [member, fname, names, kind] of TABLE) {
      api[member] = (...values) => {
        if (values.length !== names.length) {
          throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
        }
        try {
          return shape(kind, call(fname, values));
        } catch (error) {
          // Records are looked for only after the numeric path rejected an argument.
          if (error instanceof TypeError && values.some((a) => isUncertain(a) || hasMeasured(a))) {
            return measured(member, fname, names, values);
          }
          throw error;
        }
      };
    }
    return api;
  };

  const f64 = precision('rm_conjunction_wasm_call');
  const f32 = precision('rm_conjunction_wasm_call_f32');
  installNumberForms(f64, f64, f32);
  installNumberForms(f32, f64, f32);
  return Object.freeze({
    version,
    exports: x,
    functionNames,
    f64: Object.freeze(f64),
    f32: Object.freeze(f32),
  });
}
