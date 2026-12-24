// Given wasm/js/README.md, each example must run on the built package and print the block after it; the
// sections must be in order; every function has a section; every link must start with https://.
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
  const found = lines.filter((l) => /^## /.test(l));
  assert.deepEqual(found, ['## Install', '## Quick start', '## Functions', '## Numbers with an uncertainty', '## Errors', '## Number types',
    '## Accuracy', '## Release notes', '## Help', '## Technical notes']);
  assert.ok(lines[0].startsWith('# @ricemath/conjunction, for JavaScript and TypeScript'));
  assert.ok(text.includes('npm install @ricemath/conjunction'));
  assert.ok(text.includes('<!-- user-page -->'));
});

test('every public function has its own section with all parts', () => {
  // Given the member names of conjunction.d.ts.
  const names = [...readFileSync(join(jsDir, 'conjunction.d.ts'), 'utf8').matchAll(/^ {2}([a-z][A-Za-z0-9]*)\(/gm)]
    .map((m) => m[1]).filter((n, i, all) => n !== 'call' && n !== 'callUncertain' && n !== 'constructor' && all.indexOf(n) === i);
  assert.equal(names.length, 31);
  for (const n of names) {
    // When the page is searched, then the section of the function has each part.
    const start = lines.indexOf(`### \`${n}\``);
    assert.ok(start >= 0, `no section for ${n}`);
    const end = lines.findIndex((l, i) => i > start && /^#{1,3} /.test(l));
    const body = lines.slice(start, end).join('\n');
    for (const label of ['In plain words', 'Call', 'Inputs', 'Result', 'Errors', 'Example', 'Method']) {
      assert.ok(body.includes(`**${label}:**`), `${n} has no ${label}`);
    }
  }
});

test('every link starts with https:// and no line names the old repository', () => {
  lines.forEach((line, i) => {
    assert.ok(!line.includes('ricemath-conjunction-rust'),
      `README.md line ${i + 1} names ricemath-conjunction-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'),
        `README.md line ${i + 1}: link ${m[1]} must start with https:// or #`);
    }
    for (const m of line.matchAll(/\b[a-z][a-z0-9+.-]*:\/\/\S+/g)) {
      assert.ok(m[0].startsWith('https://'), `README.md line ${i + 1}: link ${m[0]} must start with https://`);
    }
  });
});

/** Every js block that a text block follows, with its expected output. */
function exampleBlocks() {
  const out = [];
  for (let i = 0; i < lines.length; i++) {
    if (!/^\s*```js$/.test(lines[i])) continue;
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

test('every example prints the block after it', () => {
  // Given each js block of this page that a text block follows.
  const blocks = exampleBlocks();
  assert.ok(blocks.length >= 32, `found ${blocks.length} examples`);

  // When the built package is packed, installed into a temporary project and each example runs.
  run('bash', [join(root, 'wasm/build-npm.sh'), '--offline'], { cwd: root });
  const dir = mkdtempSync(join(tmpdir(), 'conjunction-readme-'));
  try {
    const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', dir], { cwd: jsDir }));
    const project = join(dir, 'project');
    mkdirSync(project);
    writeFileSync(join(project, 'package.json'), '{"name":"t","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(dir, packed[0].filename)], { cwd: project });
    const head = "import { load, ConjunctionError } from '@ricemath/conjunction';\nconst m = await load();\n";
    blocks.forEach(({ code, expected }, i) => {
      writeFileSync(join(project, `example${i}.mjs`), code.includes('import ') ? `${code}\n` : `${head}${code}\n`);
      // Then the output equals the block after the example.
      assert.equal(run('node', [`example${i}.mjs`], { cwd: project }).trimEnd(), expected.trimEnd(), `example ${i}`);
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
