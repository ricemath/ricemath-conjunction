// Given the number-form inventory, every supported form must be callable and typed.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { load } from '../js/conjunction.js';

const m = await load(readFileSync('target/wasm/ricemath_conjunction_wasm.wasm'));
const camel = name => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const lines = readFileSync('docs/number-forms.tsv', 'utf8').trimEnd().split('\n');
const keys = lines.shift().split('\t');
const rows = lines.map(line => Object.fromEntries(line.split('\t').map((v, i) => [keys[i], v])));
const page = readFileSync('wasm/js/README.md', 'utf8');

test('inventory forms have an implementation or a documented exclusion', () => {
  for (const row of rows) {
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio']]) {
      if (row[column] === '-') continue;
      const member = camel(row.function) + suffix;
      assert.ok(typeof m.f64[member] === 'function' || page.includes(`\`${row.function}\``), member);
    }
  }
});

test('rounded ratio forms reject an integer that double cannot hold exactly', () => {
  assert.throws(() => m.f64.normalUpperTailRatio(9007199254740993n));
});
