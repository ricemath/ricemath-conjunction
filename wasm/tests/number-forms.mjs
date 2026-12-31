// Given the shared inventory, exercise every available form and each numeric input boundary.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { load } from '../js/conjunction.js';

const m = await load(readFileSync('target/wasm/ricemath_conjunction_wasm.wasm'));
const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const lines = readFileSync('docs/number-forms.tsv', 'utf8').trimEnd().split('\n');
const keys = lines.shift().split('\t');
const rows = lines.map(line => Object.fromEntries(line.split('\t').map((v, i) => [keys[i], v])));
const page = readFileSync('wasm/js/README.md', 'utf8').split('<!-- number-forms:start -->')[1]
  .split('<!-- number-forms:end -->')[0];
const declarations = readFileSync('wasm/js/conjunction.d.ts', 'utf8');
const fixtures = readFileSync('target/wasm/fixture_results.tsv', 'utf8').split('\n').map(x => x.split('\t'));
const decode = text => text.split(' ').map(hex => {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});
const map = (x, leaf) => Array.isArray(x) ? x.map(v => map(v, leaf))
  : x !== null && typeof x === 'object' && !('num' in x)
    ? Object.fromEntries(Object.entries(x).map(([k, v]) => [k, map(v, leaf)])) : leaf(x);

// Read only the small Rust literal grammar used by the inventory; never evaluate source text.
function example(text) {
  const tokens = text.replace(/_f64/g, '').match(/-?\d+(?:\.\d+)?(?:e[+-]?\d+)?|[A-Za-z_]\w*|[^\s]/g);
  let at = 0;
  const take = expected => assert.equal(tokens[at++], expected);
  const value = () => {
    if (tokens[at] === '[' || tokens[at] === '&') {
      if (tokens[at] === '&') at++;
      take('[');
      const first = value();
      let list = [first];
      if (tokens[at] === ';') {
        at++;
        list = Array.from({ length: Number(tokens[at++]) }, () => first);
      } else {
        while (tokens[at] === ',') { at++; list.push(value()); }
      }
      take(']');
      return list;
    }
    if (/^[A-Z]/.test(tokens[at])) {
      at++;
      take('{');
      const record = {};
      while (tokens[at] !== '}') {
        const key = tokens[at++];
        take(':');
        record[key] = value();
        if (tokens[at] === ',') at++;
      }
      take('}');
      return record;
    }
    const literal = tokens[at++];
    assert.match(literal, /^-?\d/);
    let result = Number(literal);
    if (tokens[at] === '/') { at++; result /= value(); }
    return result;
  };
  const args = [value()];
  while (tokens[at] === ',') { at++; args.push(value()); }
  assert.equal(at, tokens.length);
  return args;
}

function fixtureExample(name, member) {
  const number = m.functionNames.indexOf(name);
  const row = fixtures.find(c => c[0] === 'R' && c[1] === 'f64' && Number(c[2]) === number && c[6] === '0');
  assert.ok(row, `${name}: successful fixture`);
  const values = decode(row[4]);
  const signature = declarations.match(new RegExp(`^  ${member}\\((.*?)\\):`, 'm'))[1];
  const lengths = { State: 6, Vec3: 3, Cov3: 6, Encounter: 5, number: 1 };
  let at = 0;
  const args = signature.split(', ').map(param => {
    const kind = param.split(': ')[1];
    const length = lengths[kind];
    assert.ok(length, `${name}: ${kind}`);
    const group = values.slice(at, at += length);
    return length === 1 ? group[0] : group;
  });
  assert.equal(at, values.length);
  return args;
}

function rational(x) {
  // Inventory decimal examples are short finite literals, so their printed form is the source value.
  const text = String(x);
  const digits = text.replace('.', '');
  const den = 10n ** BigInt(text.includes('.') ? text.length - text.indexOf('.') - 1 : 0);
  return den === 1n ? BigInt(digits) : { num: BigInt(digits), den };
}

for (const row of rows) {
  const member = camel(row.function);
  for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
    const name = member + suffix;
    if (row[column] === '-') {
      test(`${name}: absent forms stay absent`, () => assert.equal(m.f64[name], undefined));
      continue;
    }
    if (typeof m.f64[member] !== 'function') {
      test(`${name}: documented exclusion`, () => assert.match(page,
        new RegExp(`\\| \\x60${row.function}\\x60 \\| [^|]+\\|`)));
      continue;
    }
    test(`${name}: inventory example agrees with the plain precision`, () => {
      assert.equal(typeof m.f64[name], 'function');
      assert.equal(typeof m.f32[name], 'function');
      const args = row.example ? example(row.example) : fixtureExample(row.function, member);
      // Rust orders caller draws before alpha; the established JavaScript API orders alpha first.
      if (row.function === 'pc_monte_carlo') [args[3], args[4]] = [args[4], args[3]];
      const input = column === 'f32' ? args : map(args, rational);
      const expected = m[column === 'f32' ? 'f32' : 'f64'][member](...args);
      for (const api of [m.f64, m.f32]) assert.deepEqual(api[name](...input), expected);
      if (column === 'ratio') {
        const pairs = map(input, x => typeof x === 'bigint' ? { num: x, den: 1n } : x);
        assert.deepEqual(m.f64[name](...pairs), expected);
      }
      if (column === 'f32') {
        map(expected, x => { assert.equal(x, Math.fround(x)); return x; });
      }
      // Replace every numeric leaf, including fields of structures and array entries.
      let count = 0;
      map(args, x => { count++; return x; });
      const badValues = column === 'f32' ? [2 ** 128]
        : [9007199254740993n, { num: 1n, den: 0n }, 1n << 63n, -(1n << 63n) - 1n,
          { num: 1n << 63n, den: 1n }, { num: 1n, den: 1n << 63n }, 1];
      for (const bad of badValues) {
        for (let target = 0; target < count; target++) {
          let index = 0;
          const invalid = map(input, x => index++ === target ? bad : x);
          assert.throws(() => m.f64[name](...invalid), `${name}: leaf ${target}`);
        }
      }
    });
  }
}

test('rounded ratios reject 2^53+1 and accept exactly representable large integers', () => {
  assert.equal(typeof m.f64.normalUpperTailRatio, 'function');
  assert.throws(() => m.f64.normalUpperTailRatio(9007199254740993n), RangeError);
  assert.throws(() => m.f64.normalUpperTailRatio({ num: -9007199254740993n, den: -1n }), RangeError);
  assert.equal(m.f64.normalUpperTailRatio(1n << 62n), 0);
  assert.equal(m.f64.normalUpperTailRatio(-(1n << 63n)), 1);
});

test('fraction conversion rounds once, including halfway ties and negative denominators', () => {
  const cases = [
    [{ num: 1n, den: 10n }, 0.1],
    [{ num: 9007199254740993n, den: 9007199254740992n }, 1],
    [{ num: 9007199254740995n, den: 9007199254740992n }, 1 + 2 ** -51],
    [{ num: 9007199254740993n, den: 9007199254740994n }, 1 - 2 ** -53],
    [{ num: 1n, den: -10n }, -0.1],
    [{ num: 9223372036854775807n, den: 9223372036854775806n }, 1],
  ];
  for (const [value, expected] of cases) {
    assert.equal(m.f64.normalUpperTailRatio(value), m.f64.normalUpperTail(expected));
    if (expected > 0) assert.equal(m.f64.encounterDurationRatio(0n, 2n, value), expected);
  }
});

test('F32 recursively rounds typed-array inputs and rejects wrong argument counts', () => {
  const r = new Float64Array([1.00000001, 0, 0]);
  const c = { xx: 1, xy: 0, xz: 0, yy: 1, yz: 0, zz: 1 };
  assert.equal(m.f64.mahalanobis3dCombinedF32(r, c), m.f32.mahalanobis3dCombined([1, 0, 0], c));
  assert.throws(() => m.f64.normalIntervalF32(0));
  assert.throws(() => m.f64.normalIntervalRatio(0n));
});


test('single precision rejects result overflow and nonnumeric arguments', () => {
  assert.throws(() => m.f64.encounterDurationF32(0, 1e-30, 1e30));
  assert.throws(() => m.f64.normalUpperTailF32(0n), TypeError);
  assert.throws(() => m.f64.normalUpperTailF32(NaN), RangeError);
});


test('suffix forms preserve enumeration used by plain-API consumers', () => {
  assert.equal(Object.keys(m.f64).length, m.functionNames.length + 1);
  assert.deepEqual(Object.keys(m.f32), Object.keys(m.f64));
  assert.ok(!Object.keys(m.f64).some(name => /F32$|Ratio$/.test(name)));
  assert.ok(Object.getOwnPropertyNames(m.f64).includes('normalUpperTailRatio'));
});
