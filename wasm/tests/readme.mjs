// Given wasm/js/README.md, its first Node example must run on the built package and print the output of
// its comments; the sections must be in order; every link must start with https://.
// Run: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const jsDir = join(root, 'wasm/js');
const text = readFileSync(join(jsDir, 'README.md'), 'utf8');
const lines = text.split('\n');

/** Run a command; fail the test with its output when it does not exit 0. */
function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 28, ...options });
  assert.equal(r.status, 0, `${cmd} ${args.join(' ')} failed:\n${r.stdout}\n${r.stderr}`);
  return r.stdout;
}

test('sections are in the order of the row', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, ['# @ricemath/conjunction', '## Install', '## Example (Node)',
    '## Example (browser)', '## Functions', '## Errors', '## Numbers and accuracy', '## Documentation',
    '## Licence']);
  assert.ok(text.includes('npm install @ricemath/conjunction'));
  assert.ok(text.includes('https://github.com/ricemath/ricemath-conjunction/blob/HEAD/docs/wasm.md'));
});

test('every link starts with https:// and no line names the old repository', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-conjunction-rust'),
      `README.md line ${i + 1} names ricemath-conjunction-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://'), `README.md line ${i + 1}: link ${m[1]} must start with https://`);
    }
    for (const m of line.matchAll(/\b[a-z][a-z0-9+.-]*:\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `README.md line ${i + 1}: link ${m[0]} must start with https://`);
    }
  });
});

test('the first Node example prints the output of its comments', () => {
  // Given the first code block of the section "Example (Node)".
  const start = lines.indexOf('## Example (Node)');
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  assert.ok(start >= 0 && open > start && close > open, 'a js block follows ## Example (Node)');
  const code = lines.slice(open + 1, close);
  const expected = [];
  for (const line of code) {
    const m = line.match(/console\.log\(.*\);\s*\/\/ (.*)$/);
    if (m) expected.push(m[1]);
  }
  assert.ok(expected.length >= 2, 'the example has expected output in comments');

  // When the built package is packed, installed into a temporary project and the example runs.
  run('bash', [join(root, 'wasm/build-npm.sh'), '--offline'], { cwd: root });
  const dir = mkdtempSync(join(tmpdir(), 'conjunction-readme-'));
  try {
    const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', dir], { cwd: jsDir }));
    const project = join(dir, 'project');
    mkdirSync(project);
    writeFileSync(join(project, 'package.json'), '{"name":"t","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(dir, packed[0].filename)], { cwd: project });
    writeFileSync(join(project, 'example.mjs'), `${code.join('\n')}\n`);
    const out = run('node', ['example.mjs'], { cwd: project });

    // Then the output equals the comments.
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
