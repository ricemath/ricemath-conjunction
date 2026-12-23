// JavaScript wrapper of the conjunction WebAssembly module. It computes nothing: every number comes
// from the module. ES module for Node 22 and browsers; no import, no network.

/** Status kinds of the C library, and the code of a wrong call of the module. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NO_CONVERGENCE: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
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
    /** @type {Record<string, (...args: any[]) => any>} */
    const api = { call };
    for (const [member, fname, names, kind] of TABLE) {
      api[member] = (...values) => {
        if (values.length !== names.length) {
          throw new ConjunctionError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
        }
        return shape(kind, call(fname, values));
      };
    }
    return Object.freeze(api);
  };

  return Object.freeze({
    version,
    exports: x,
    functionNames,
    f64: precision('rm_conjunction_wasm_call'),
    f32: precision('rm_conjunction_wasm_call_f32'),
  });
}
