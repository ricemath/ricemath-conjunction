// Given the built module, declarations must describe exactly the runtime value and function names.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/conjunction.js';
const source = readFileSync(new URL('../js/conjunction.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/conjunction.d.ts', import.meta.url), 'utf8');
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const names = (text, pattern) => [...new Set([...text.matchAll(pattern)].map(m => m[1]))].sort();
const exported = names(source, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm);
assert.deepEqual(exported, Object.keys(wrapper).sort());
assert.deepEqual(names(declarations, /^export\s+(?:declare\s+)?(?:const|class|function)\s+(\w+)/gm), exported);
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_conjunction_wasm.wasm'));
const body = declarations.match(/export interface Functions extends NumberForms\s*\{(.*?)\n\}/s);
assert.ok(body, 'Functions declaration missing');
const forms = readFileSync(new URL('../js/number-forms.d.ts', import.meta.url), 'utf8');
assert.deepEqual(names(body[1] + forms, /^\s+(\w+)\(/gm), Object.getOwnPropertyNames(m.f64).sort());
assert.deepEqual(Object.getOwnPropertyNames(m.f32).sort(), Object.getOwnPropertyNames(m.f64).sort());
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
// The package is published to npm (wasm/build-npm.sh, .github/workflows/npm.yml): no "private" key.
assert.equal(pkg.private, undefined);
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.deepEqual(Object.keys(pkg[key] ?? {}), [], key);
}
console.log(`types check: ${exported.length} value exports, ${Object.getOwnPropertyNames(m.f64).length} Functions members`);
