// Given the built module, declarations must describe exactly the runtime value and function names.
import assert from node:assert/strict;
import { readFileSync } from node:fs;
import * as wrapper from ../js/conjunction.js;
const source = readFileSync(new URL(../js/conjunction.js, import.meta.url), utf8);
const declarations = readFileSync(new URL(../js/conjunction.d.ts, import.meta.url), utf8);
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const names = (text, pattern) => [...text.matchAll(pattern)].map(m => m[1]).sort();
const exported = names(source, /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm);
assert.deepEqual(exported, Object.keys(wrapper).sort());
assert.deepEqual(names(declarations, /^export\s+(?:declare\s+)?(?:const|class|function)\s+(\w+)/gm), exported);
const m = await wrapper.load(readFileSync(process.argv[2] ?? target/wasm/ricemath_conjunction_wasm.wasm));
const body = declarations.match(/export interface Functions\s*\{([^}]+)\}/s);
assert.ok(body, Functions