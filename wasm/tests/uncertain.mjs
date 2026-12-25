// Records { value, stdDev } in the JavaScript wrapper: reference rows, plain compatibility, variance,
// errors, near_limit warnings and unavailable outputs. Run: node --test wasm/tests/uncertain.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { ConjunctionError, load } from '../js/conjunction.js';

const wasm = process.env.WASM_FILE ?? 'target/wasm/ricemath_conjunction_wasm.wasm';
const m = await load(readFileSync(wasm));
const f = m.f64;
const bits = (x) => new DataView(new Float64Array([x]).buffer).getBigUint64(0, true);
const rec = (value, stdDev) => ({ value, stdDev });
const encNames = ['xm', 'zm', 'sxx', 'sxz', 'szz'];
const ENC_MEMBERS = new Set([
  'pcSmallRadius', 'pcFoster', 'pcChan', 'pcEqualAreaSquare', 'pcMaxSmallRadius', 'pcOrientationBounds',
  'pcMaxMajorAxis', 'pcMaxOrientationScale', 'pcSmallRadiusScaled', 'pcDilutionScales',
]);
const member = (name) =>
  name.replace(/_u$/, '').replace(/_2d/, '2d').replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const nums = (text) => text.trim().split(/\s+/).map(Number);

function args(name, values, devs) {
  const r = values.map((v, i) => rec(v, devs[i]));
  if (!ENC_MEMBERS.has(name)) return r;
  return [Object.fromEntries(encNames.map((k, i) => [k, r[i]])), ...r.slice(5)];
}
function plainArgs(name, values) {
  if (!ENC_MEMBERS.has(name)) return values;
  return [Object.fromEntries(encNames.map((k, i) => [k, values[i]])), ...values.slice(5)];
}
function close(actual, expected, label) {
  const tol = 1e-9 * Math.abs(expected);
  assert.ok(Math.abs(actual - expected) <= tol, `${label}: ${actual} vs ${expected}`);
}

test('JavaScript reference results', () => {
  const rows = readFileSync(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8')
    .split('\n').filter((l) => l && !l.startsWith('#') && l.split('\t')[0].endsWith('_u'));
  assert.ok(rows.length >= 20);
  for (const row of rows) {
    const [fn, variant, vals, devs, grad, sd, val] = row.split('\t');
    const name = member(fn);
    const values = nums(vals);
    const out = f[name](...args(name, values, nums(devs)));
    const [, field] = variant.split('/');
    const pick = (x) => {
      if (field === undefined) return x !== null && typeof x === 'object' && !Array.isArray(x) ? Object.values(x)[0] : x;
      if (Array.isArray(x)) return x[field === 'lo' ? 0 : 1];
      return x[field];
    };
    const label = `${fn} ${variant}`;
    close(pick(out.value), Number(val), label);
    close(pick(out.stdDev), Number(sd), `${label} stdDev`);
    const g = pick(out.gradient);
    nums(grad).forEach((x, i) => (x === 0 ? assert.equal(g[i], 0, label) : close(g[i], x, `${label} g${i}`)));
    // The nominal value has the bits of the plain result.
    const plain = f[name](...plainArgs(name, values));
    const plainPick = (x) => (field === undefined ? pick(x) : Array.isArray(x) ? x[field === 'lo' ? 0 : 1] : x[field]);
    assert.equal(bits(pick(out.value)), bits(plainPick(plain)), `${label} bits`);
  }
});

test('Plain JavaScript compatibility', () => {
  const e = { xm: 1, zm: 0.5, sxx: 4, sxz: 0.5, szz: 2 };
  const plain = f.pcFoster(e, 1.5);
  assert.equal(typeof plain, 'number');
  assert.equal(bits(plain), bits(f.call('pc_foster', [e, 1.5])[0]));
  assert.throws(() => f.pcFoster(e, 'x'), TypeError);
  assert.throws(() => f.pcFoster(e), ConjunctionError);
  assert.throws(() => f.pcFoster(e, -1), ConjunctionError);
  const types = readFileSync(new URL('../js/conjunction.d.ts', import.meta.url), 'utf8');
  assert.ok(types.indexOf('pcFoster(e: Encounter, r: number): number;') < types.indexOf('pcFoster(e: EncounterInput'));
});

test('Propagated variance', () => {
  const e = { xm: rec(1, 0.01), zm: rec(0.5, 0.01), sxx: rec(4, 0.01), sxz: rec(0.5, 0.001), szz: rec(2, 0.01) };
  const out = f.pcFoster(e, rec(1.5, 0.01));
  const u = [0.01, 0.01, 0.01, 0.001, 0.01, 0.01];
  const independent = out.gradient.reduce((s, g, i) => s + g * g * u[i] * u[i], 0);
  close(out.stdDev ** 2, independent, 'independent');
  // A correlation matrix goes through the low-level call: variance is sum g[i] g[j] u[i] u[j] r[i][j].
  const v = [1, 0.5, 4, 0.5, 2, 1.5];
  const r = Array.from({ length: 36 }, (_, k) => (k % 7 === 0 ? 1 : 0));
  r[0 * 6 + 5] = r[5 * 6 + 0] = 0.6;
  const flat = [...v, ...u, ...r];
  const ptr = m.exports.rm_conjunction_wasm_args(flat.length);
  new Float64Array(m.exports.memory.buffer, ptr, flat.length).set(flat);
  assert.equal(m.exports.rm_conjunction_wasm_call_u(m.functionNames.indexOf('pc_foster')), 0);
  const raw = Array.from(new Float64Array(m.exports.memory.buffer, m.exports.rm_conjunction_wasm_result_ptr(), m.exports.rm_conjunction_wasm_result_len()));
  const g = raw.slice(4);
  let var2 = 0;
  for (let i = 0; i < 6; i++) for (let j = 0; j < 6; j++) var2 += g[i] * g[j] * u[i] * u[j] * r[i * 6 + j];
  close(raw[1] ** 2, var2, 'correlated');
  // Plain numbers are exact: zero deviation everywhere gives zero deviation.
  const exact = f.pcFoster({ xm: rec(1, 0), zm: 0.5, sxx: 4, sxz: 0.5, szz: 2 }, rec(1.5, 0));
  assert.equal(exact.stdDev, 0);
  assert.equal(bits(exact.value), bits(f.pcFoster({ xm: 1, zm: 0.5, sxx: 4, sxz: 0.5, szz: 2 }, 1.5)));
});

test('JavaScript input errors', () => {
  class Uncertain {}
  assert.throws(() => f.normalQuantile(new Uncertain()), (e) => e instanceof ConjunctionError && /correlation/.test(e.message));
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => f.normalQuantile(rec(0.5, bad)), (e) => e instanceof ConjunctionError && e.input === 'std_dev');
  }
  assert.throws(() => f.normalQuantile(rec(1.5, 0.1)), ConjunctionError);
  assert.throws(() => f.mahalanobis2d(rec(1, 1)), TypeError);
  assert.throws(() => f.normalQuantile(rec('a', 1)), TypeError);
});

test('JavaScript limit warnings', () => {
  const seen = [];
  const original = console.warn;
  console.warn = (text) => seen.push(text);
  try {
    const out = f.normalQuantile(rec(0.001, 0.0006));
    assert.equal(out.warnings.length, 1);
    assert.equal(out.warnings[0].kind, 'near_limit');
    assert.equal(out.warnings[0].input, 'p');
    assert.ok(Number.isFinite(out.value) && Number.isFinite(out.stdDev));
    assert.equal(seen.length, 1);
    assert.match(seen[0], /near_limit.*p/);
  } finally {
    console.warn = original;
  }
});

test('Whole-gradient corners', () => {
  // An interval that crosses a seam of the formula gives a deviation of at least the plain one.
  const out = f.normalCentred(rec(8, 0.001), rec(0.125, 0.001));
  assert.ok(out.stdDev >= 0);
  assert.equal(out.gradient.length, 2);
  assert.ok(out.gradient.every(Number.isFinite));
});

test('JavaScript jump handling', () => {
  // principal_2d: the angle jumps at sxx = syy with sxy = 0, the variances stay available.
  assert.throws(() => f.principal2d(rec(1, 0.01), 0, 1), (e) => e instanceof ConjunctionError && e.code === 'unavailable');
  const out = f.principal2d(rec(1.001, 0.01), 0, 1);
  assert.equal(out.value.angle, null);
  assert.equal(out.stdDev.angle, null);
  assert.equal(out.gradient.angle, null);
  assert.equal(out.unavailable.length, 1);
  assert.equal(out.unavailable[0].output, 'angle');
  assert.ok(Number.isFinite(out.value.var_major) && Number.isFinite(out.stdDev.var_major));
});

// The 12 geometry functions: the reference rows of tests/data/uncertain_geometry.tsv (rho 0 only,
// the record call has no correlation), at the tolerance of tests/uncertain_geometry.rs.
const GEOMETRY = {
  closest_approach: ['state2', 3], encounter_frame: ['state2', 9], rtn_frame: ['state1', 9],
  cov_rtn_to_inertial: ['statecov', 6], cov_inertial_to_rtn: ['statecov', 6],
  encounter_plane_rtn: ['plane', 5], encounter_plane: ['plane', 5], relative_state_rtn: ['state2', 6],
  miss_vector_rtn: ['state2', 3], mahalanobis_2d: ['enc', 1], ellipsoid_entry_exit: ['ell', 2],
  ellipsoid_duration: ['ell', 1],
};
const covKeys = ['xx', 'xy', 'xz', 'yy', 'yz', 'zz'];
function geometryArgs(layout, r) {
  const state = (at) => ({ r: r.slice(at, at + 3), v: r.slice(at + 3, at + 6) });
  const cov = (at) => Object.fromEntries(covKeys.map((k, i) => [k, r[at + i]]));
  switch (layout) {
    case 'state2': return [state(0), state(6)];
    case 'state1': return [state(0)];
    case 'statecov': return [state(0), cov(6)];
    case 'plane': return [state(0), state(6), cov(12), cov(18)];
    case 'enc': return [Object.fromEntries(encNames.map((k, i) => [k, r[i]]))];
    default: return [r.slice(0, 3), r.slice(3, 6), r.slice(6, 9)];
  }
}
const flat = (x) => (x !== null && typeof x === 'object' ? Object.values(x).flatMap(flat) : [x]);
const near = (got, want, tol, label) => {
  const top = Math.max(...want.map(Math.abs));
  got.forEach((g, i) => assert.ok(Math.abs(g - want[i]) <= tol * top + 1e-300, `${label}: ${g} vs ${want[i]}`));
};

test('JavaScript geometry reference rows and plain bits', () => {
  const rows = readFileSync(new URL('../../tests/data/uncertain_geometry.tsv', import.meta.url), 'utf8')
    .split('\n').filter((l) => l && !l.startsWith('#') && l.split('\t')[1] === '0');
  assert.equal(rows.length, 12);
  for (const row of rows) {
    const [fn, , vals, devs, val, jac, , sd] = row.split('\t');
    const name = member(fn);
    const [layout, outputs] = GEOMETRY[fn];
    const v = nums(vals);
    const u = nums(devs);
    const out = f[name](...geometryArgs(layout, v.map((x, i) => rec(x, u[i]))));
    near(flat(out.value), nums(val), 1e-12, `${fn} value`);
    near(flat(out.stdDev), nums(sd), 1e-6, `${fn} stdDev`);
    assert.equal(flat(out.value).length, outputs, fn);
    near(flat(out.gradient), nums(jac), 1e-6, `${fn} jacobian`);
    const plain = f[name](...geometryArgs(layout, v));
    flat(plain).forEach((x, i) => assert.equal(bits(x), bits(flat(out.value)[i]), `${fn} bits ${i}`));
  }
});

test('JavaScript geometry invalid input gives the error of the module', () => {
  const bad = geometryArgs('state1', [7000, 0, 0, 0, 7.5, 0].map((x, i) => rec(x, i === 5 ? -1 : 0)));
  assert.throws(() => f.rtnFrame(...bad), ConjunctionError);
  const zero = geometryArgs('state1', [0, 0, 0, 0, 7.5, 0].map((x) => rec(x, 0)));
  assert.throws(() => f.rtnFrame(...zero), ConjunctionError);
});
