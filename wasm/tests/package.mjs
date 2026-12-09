// Given the npm package of wasm/js/, packed and installed into a temporary folder, load() with no
// argument and load(bytes) must give the recorded fixture result. Run: node --test wasm/tests/package.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const jsDir = join(root, 'wasm/js');
const pkg = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));

/** Run a command; fail the test with its output when it does not exit 0. */
function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 28, ...options });
  assert.equal(r.status, 0, `${cmd} ${args.join(' ')} failed:\n${r.stdout}\n${r.stderr}`);
  return r.stdout;
}

const bitsOf = (values) => {
  const view = new DataView(new ArrayBuffer(8));
  return values.map((value) => {
    view.setFloat64(0, value, true);
    return view.getBigUint64(0, true).toString(16).padStart(16, '0');
  }).join(' ');
};
const decode = (text) => text === '' ? [] : text.split(' ').map((hex) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, BigInt(`0x${hex}`), true);
  return view.getFloat64(0, true);
});

test('package.json is publishable', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/conjunction');
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/m)[1]);
  const repo = cargo.match(/^repository = "([^"]+)"/m)[1];
  assert.equal(pkg.repository.url, `git+${repo}.git`,
    `package.json "repository.url" must be "git+" + Cargo.toml repository + ".git"`);
  assert.equal(pkg.repository.directory, 'wasm/js', 'package.json "repository.directory" must be "wasm/js"');
  assert.equal(pkg.version, cargo.match(/^version = "([^"]+)"/m)[1],
    'package.json "version" must equal the root Cargo.toml version');
  assert.ok(pkg.homepage?.startsWith(repo), `package.json "homepage" must start with ${repo}`);
  assert.ok(pkg.bugs?.url?.startsWith(repo), `package.json "bugs.url" must start with ${repo}`);
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.includes('webassembly') && pkg.keywords.includes('wasm'),
    'package.json "keywords" must include "webassembly" and "wasm"');
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.engines.node, '>=22');
  for (const f of ['conjunction.js', 'conjunction.d.ts', 'conjunction.wasm', 'README.md',
    'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
});

test('npm pack tarball installs and load() reads the packaged module', async () => {
  // Given the output of wasm/build-npm.sh.
  run('bash', [join(root, 'wasm/build-npm.sh')], { cwd: root });
  for (const f of ['conjunction.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(existsSync(join(jsDir, f)), `build-npm.sh made wasm/js/${f}`);
  }
  const tsv = run('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-conjunction-wasm',
    '--example', 'fixture_results'], { cwd: root });
  const record = tsv.split('\n').map((line) => line.split('\t'))
    .find((c) => c.length === 8 && c[0] === 'R' && c[1] === 'f64' && c[6] === '0' && c[5] !== '');
  assert.ok(record, 'a recorded f64 result with status 0');
  const [, , number, , argumentsBits, expected] = record;

  const dir = mkdtempSync(join(tmpdir(), 'conjunction-npm-'));
  try {
    // When the package is packed.
    const packed = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', dir], { cwd: jsDir }));
    const listed = packed[0].files.map((f) => f.path).sort();
    const allowed = new Set([...pkg.files, 'package.json']);
    assert.ok(listed.includes('conjunction.wasm'), 'tarball lists conjunction.wasm');
    for (const f of listed) assert.ok(allowed.has(f), `tarball file ${f} is in "files"`);
    // npm pack reads the files of wasm/js/, so each listed file is read from there.
    for (const f of listed) {
      const bytes = readFileSync(join(jsDir, f));
      assert.ok(!bytes.includes('ricemath-conjunction-rust'),
        `tarball file ${f} must not contain "ricemath-conjunction-rust"`);
    }
    console.log(`npm pack files: ${listed.join(', ')}`);

    // And installed into a temporary project.
    const project = join(dir, 'project');
    mkdirSync(project);
    writeFileSync(join(project, 'package.json'), '{"name":"t","private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock',
      join(dir, packed[0].filename)], { cwd: project });
    const installed = join(project, 'node_modules/@ricemath/conjunction');
    const { load } = await import(pathToFileURL(join(installed, 'conjunction.js')).href);

    // Then load() with no argument gives the recorded value.
    const m = await load();
    assert.equal(m.version, pkg.version);
    const name = m.functionNames[Number(number)];
    assert.equal(bitsOf(m.f64.call(name, decode(argumentsBits))), expected);
    // And load(bytes) still works.
    const m2 = await load(readFileSync(join(installed, 'conjunction.wasm')));
    assert.equal(bitsOf(m2.f64.call(name, decode(argumentsBits))), expected);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
