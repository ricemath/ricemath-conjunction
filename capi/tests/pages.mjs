// Given docs/c-api.md, each C example must compile, run and print the block after it; each function of
// the header has its own section.
// Run after `cargo build --release -p ricemath-conjunction-capi`: node --test capi/tests/pages.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const lines = readFileSync(join(root, 'docs/c-api.md'), 'utf8').split('\n');
const header = readFileSync(join(root, 'capi/include/ricemath_conjunction.h'), 'utf8');

test('every function of the header has its own section with all parts', () => {
  const names = [...header.matchAll(/^int32_t rm_conjunction_([a-z0-9_]+)\(/gm)].map((m) => m[1])
    .filter((n) => !n.endsWith('_f32') && n !== 'error_kind');
  assert.equal(names.length, 34);
  for (const n of names) {
    const start = lines.indexOf(`### \`${n}\``);
    assert.ok(start >= 0, `no section for ${n}`);
    const end = lines.findIndex((l, i) => i > start && /^#{1,3} /.test(l));
    const body = lines.slice(start, end).join('\n');
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(body.includes(`**${label}:**`), `${n} has no ${label}`);
    }
    assert.ok(body.includes(`int32_t rm_conjunction_${n}(`), `${n}: the call is not the declaration of the header`);
  }
});

test('the sections are in order and every link is absolute', () => {
  const found = lines.filter((l) => /^## /.test(l));
  assert.deepEqual(found, ['## Install', '## Quick start', '## Functions', '## Measured calls', '## Errors', '## Number types',
    '## Accuracy', '## Prebuilt archives', '## Release notes', '## Help',
    '## Uncertainty propagation', '## Numbers with an uncertainty', '## Technical notes']);
  lines.forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `line ${i + 1}: link ${m[1]}`);
    }
  });
});

/** Every c block that a text block follows, with its expected output. */
function exampleBlocks() {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (!/^\s*```c$/.test(lines[i])) continue;
    const pad = lines[i].indexOf('`');
    const close = lines.findIndex((l, j) => j > i && l.trim() === '```');
    let next = close + 1;
    while (next < lines.length && lines[next].trim() === '') next++;
    if (lines[next]?.trim() !== '```text') continue;
    const end = lines.findIndex((l, j) => j > next && l.trim() === '```');
    out.push({
      code: lines.slice(i + 1, close).map((l) => l.slice(pad)).join('\n'),
      expected: lines.slice(next + 1, end).map((l) => l.slice(pad)).join('\n'),
    });
  }
  return out;
}

test('every example compiles, runs and prints the block after it', () => {
  // Given each c block of this page that a text block follows.
  const blocks = exampleBlocks();
  assert.ok(blocks.length >= 32, `found ${blocks.length} examples`);
  const dir = mkdtempSync(join(tmpdir(), 'conjunction-c-'));
  try {
    const head = '#include "ricemath_conjunction.h"\n#include <stdio.h>\nint main(void) {\n';
    blocks.forEach(({ code, expected }, i) => {
      // When the example is compiled with the header and the static library, and run.
      const source = code.includes('int main') ? `${code}\n` : `${head}${code}\nreturn 0;\n}\n`;
      writeFileSync(join(dir, `e${i}.c`), source);
      const cc = spawnSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I',
        join(root, 'capi/include'), join(dir, `e${i}.c`),
        join(root, 'target/release/libricemath_conjunction_capi.a'), '-ldl', '-lpthread', '-lm',
        '-o', join(dir, `e${i}`)], { encoding: 'utf8' });
      assert.equal(cc.status, 0, `example ${i} does not compile:\n${cc.stderr}`);
      const r = spawnSync(join(dir, `e${i}`), [], { encoding: 'utf8' });
      // Then its output equals the block after it.
      assert.equal(r.stdout.trimEnd(), expected.trimEnd(), `example ${i}`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
