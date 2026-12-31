// Given native fixture records, every wasm call must return the same status, field and bits.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ConjunctionError, STATUS } from '../js/conjunction.js';
const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_conjunction_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const decode = text => text === '' ? [] : text.split(' ').map(hex => {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});
const bits = values => values.map(value => {
  view.setFloat64(0, value, true);
  return view.getBigUint64(0, true).toString(16).padStart(16, '0');
}).join(' ');
// Given each replay row, exercise the named interface using declaration-order groups.
const groups = [
  [6, 6], [6, 6], [6], [6, 6], [6, 6], [6, 6, 6, 6],
  [1, 1, 1], [5], [5, 1], [1, 1], [1, 1], [5, 1], [5, 1],
  [5, 1], [5, 1], [1, 1, 1, 1], [1, 1, 1], [5, 1], [5, 1],
  [5, 1], [5, 1, 1], [5, 1, 1], [1], [1], [1], [3, 3, 3],
  [3, 3, 3], [6, 6, 6, 6], [6, 6], [6, 6], [6, 36, 1, 1, -1],
  [3, 3, 6, 6], [3, 6], [1],
];
const flattenResult = value => typeof value === 'number' ? [value]
  : Object.values(value).flatMap(flattenResult);
assert.equal(m.functionNames.length, 34);
assert.equal(new Set(m.functionNames).size, 34);
assert.equal(m.version, readFileSync('Cargo.toml', 'utf8').match(/^version = "([^"]+)"/m)[1]);
const seen = new Set();
const cases = new Set();
let count = 0;
let end;
let differences = 0;
const difference = message => {
  if (differences++ < 20) console.error(message);
};
const text = readFileSync(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8');
for (const line of text.trimEnd().split('\n')) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    assert.match(line, /^END [0-9]+$/);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'record after END');
  const cells = line.split('\t');
  assert.equal(cells.length, 8, 'malformed record');
  const [tag, precision, number, name, argumentsBits, expected, status, field] = cells;
  assert.equal(tag, 'R');
  assert.ok(precision === 'f64' || precision === 'f32');
  assert.match(number, /^(0|[1-9][0-9]*)$/);
  assert.ok(Number(number) < m.functionNames.length, 'unknown function number');
  assert.match(status, /^(0|[1-9][0-9]*)$/);
  assert.notEqual(Number(status), 100, 'BadCall is not a fixture result');
  const key = `${precision}:${name}`;
  assert.ok(!cases.has(key), `duplicate case ${key}`);
  cases.add(key);
  decode(expected);
  const args = decode(argumentsBits);
  let actual = [];
  let actualStatus = 0;
  let actualField = '-';
  try {
    actual = m[precision].call(m.functionNames[Number(number)], args);
  } catch (error) {
    if (!(error instanceof ConjunctionError)) throw error;
    actualStatus = error.status;
    actualField = error.input || '-';
  }
  if (actualStatus !== Number(status) || actualField !== field || bits(actual) !== expected) {
    difference(`${key}: expected ${status}/${field}/${expected}; got ${actualStatus}/${actualField}/${bits(actual)}`);
  }
  const fname = m.functionNames[Number(number)];
  const member = fname.replace(/_([a-z0-9])/g, (_, letter) => letter.toUpperCase());
  let at = 0;
  const namedArgs = groups[Number(number)].map(length => {
    const values = length < 0 ? args.slice(at, at = args.length) : args.slice(at, at += length);
    return length === 1 ? values[0] : values;
  });
  assert.equal(at, args.length);
  try {
    assert.equal(bits(flattenResult(m[precision][member](...namedArgs))), expected);
    assert.equal(actualStatus, 0);
  } catch (error) {
    if (!(error instanceof ConjunctionError)) throw error;
    assert.equal(error.status, actualStatus);
    assert.equal(error.input || '-', actualField);
    assert.ok(error.reason);
  }
  seen.add(`${precision}:${number}`);
  count++;
}
if (count !== end) difference(`END count: expected ${end}, got ${count}`);
for (const precision of ['f64', 'f32']) {
  for (let n = 0; n < m.functionNames.length; n++) {
    if (!seen.has(`${precision}:${n}`)) difference(`missing ${precision} function ${n}`);
  }
}
if (differences) throw new Error(`${differences} replay differences`);
// Named members exercise scalar, struct and record argument/result handling in both precisions.
for (const api of [m.f64, m.f32]) {
  assert.equal(bits([api.normalInterval(-1, 1)]), bits(api.call('normal_interval', [-1, 1])));
  assert.equal(bits(Object.values(api.principal2d(4, 0, 1))), bits(api.call('principal_2d', [4, 0, 1])));
  const e = { xm: 1, zm: 2, sxx: 4, sxz: 0, szz: 3 };
  assert.equal(bits(Object.values(api.pcMaxSmallRadius(e, 0.01))), bits(api.call('pc_max_small_radius', [e, 0.01])));
}
// Given malformed calls, distinguish transport errors and clear stale result lengths.
for (const api of [m.f64, m.f32]) {
  for (const action of [() => api.call('missing', []),
    () => api.normalInterval(0), () => api.call('normal_interval', [0])]) {
    assert.throws(action, error => error instanceof ConjunctionError
      && error.status === STATUS.BAD_CALL && error.code === 'bad_call' && !!error.reason);
  }
  assert.throws(() => api.normalInterval(NaN, NaN), error =>
    error instanceof ConjunctionError && error.status === 257 && error.input === 'lo'
    && error.code === 'invalid_input' && !!error.reason);
  // A public core iteration failure must retain its kind/reason and clear old results.
  assert.equal(api.normalInterval(0, 0), 0);
  assert.throws(() => api.pcChan([1500, 0, 1, 0, 1], 0.1), error =>
    error instanceof ConjunctionError && error.status === STATUS.NO_CONVERGENCE
    && error.code === 'no_convergence' && error.input === ''
    && error.reason === 'the Chan Poisson mixture');
  assert.equal(m.exports.rm_conjunction_wasm_result_len(), 0);
  assert.equal(api.normalInterval(0, 0), 0);
  assert.equal(m.exports.rm_conjunction_wasm_result_len(), 1);
}
const statusText = status => {
  const ptr = m.exports.rm_conjunction_wasm_status_name(status);
  const bytes = new Uint8Array(m.exports.memory.buffer, ptr);
  return new TextDecoder().decode(bytes.subarray(0, bytes.indexOf(0)));
};
for (const [name, status] of Object.entries(STATUS)) {
  assert.equal(statusText(status), name.toLowerCase());
}
assert.equal(m.exports.rm_conjunction_wasm_args(16777217), 0);
assert.equal(m.exports.rm_conjunction_wasm_call(34), STATUS.BAD_CALL);
assert.equal(m.exports.rm_conjunction_wasm_result_len(), 0);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
