import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

// Every child process of this check gets the same time limit. A busy machine can need
// longer than a few seconds to start a process; a short limit then fails the check
// without any fault in the change under test.
const CHILD_LIMIT_MS = 60000;

// Runs a child process. When the time limit stopped it, the error names the command and the limit.
function spawnChild(command, args, options) {
  const result = spawnSync(command, args, options);
  if (result.error?.code === 'ETIMEDOUT' || (result.status === null && result.signal)) {
    const shown = [command, ...args].join(' ').slice(0, 120);
    throw new Error(`time limit of ${options.timeout} ms was reached by: ${shown}`);
  }
  return result;
}

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'nm', 'node', 'octave', 'perl', 'perlcritic', 'perltidy',
  'prove', 'python3', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine',
  'x86_64-w64-mingw32-gcc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), 'conjunction-gate-'));
  try {
    mkdirSync(join(dir, 'bin'));
    mkdirSync(join(dir, 'tools'));
    copyFileSync(join(root, 'tools/gate.sh'), join(dir, 'tools/gate.sh'));
    mkdirSync(join(dir, '.github/workflows'), { recursive: true });
    copyFileSync(join(root, '.github/workflows/wheels.yml'), join(dir, '.github/workflows/wheels.yml'));
    return run(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function stub(dir, name, body = 'exit 0') {
  const path = join(dir, 'bin', name);
  writeFileSync(path, `#!/bin/bash\n${body}\n`);
  chmodSync(path, 0o755);
}

function runGate({ missingTool, missingTarget, rustupFails, missingModule, missingComponent } = {}) {
  return sandbox((dir) => {
    for (const tool of tools) {
      if (tool !== missingTool) stub(dir, tool);
    }
    stub(dir, 'dirname', 'printf "%s\\n" "${1%/*}"');
    if (missingTool !== 'cargo') {
      stub(dir, 'cargo', `if [[ "$2" == --version ]]; then
  [[ "$1" != '${missingComponent}' ]] || exit 1
  exit 0
fi
printf 'unexpected cargo invocation\\n' >&2
exit 73`);
    }
    if (missingTool !== 'rustup') {
      stub(dir, 'rustup', rustupFails ? 'exit 9' :
        `if [[ -n "\${RUSTUP_TOOLCHAIN:-}" ]]; then
  printf 'ambient toolchain pin still set\\n' >&2
  exit 9
fi
printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`);
    }
    if (missingModule) {
      const tool = missingModule === 'pytest' ? 'python3' : 'perl';
      stub(dir, tool, `[[ "$*" != *'${missingModule}'* ]]`);
    }
    return spawnChild('/bin/bash', ['tools/gate.sh'], {
      cwd: dir,
      env: {
        HOME: dir,
        PATH: join(dir, 'bin'),
        RICEMATH_JS_TOOLS: join(dir, 'js-tools'),
        RUSTUP_TOOLCHAIN: 'pinned',
      },
      encoding: 'utf8',
      timeout: CHILD_LIMIT_MS,
    });
  });
}

function assertFailure(result, message, beforeCargo = false) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  if (beforeCargo) assert.doesNotMatch(result.stdout + result.stderr, /== cargo/);
}

test('complete prerequisites reach the first build command', () => {
  const result = runGate();
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /gate: ERROR:|SKIPPED|GATE GREEN/);
});

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), `required tool ${tool} is not installed`, true);
  });
}
for (const target of targets) {
  test(`missing Rust target ${target}`, () => {
    assertFailure(runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('rustup failure has a distinct diagnostic', () => {
  assertFailure(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`missing module ${module}`, () => {
    assertFailure(runGate({ missingModule: module }),
      `required ${module === 'pytest' ? 'Python' : 'Perl'} module ${module} is missing`);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing Rust component ${component}`, () => {
    assertFailure(runGate({ missingComponent: component }),
      `required Rust component ${component === 'fmt' ? 'rustfmt' : 'clippy'} is missing`);
  });
}

function workflowCheck(contents) {
  const marker = 'step "workflow actions are pinned by full commit hash"';
  const start = gate.indexOf(marker);
  assert.ok(start >= 0, 'workflow action check is present');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.ok(end > start, 'workflow action check has a following step');
  const block = gate.slice(start + marker.length, end);
  return sandbox((dir) => {
    if (contents !== undefined) {
      mkdirSync(join(dir, '.github/workflows'), { recursive: true });
      writeFileSync(join(dir, '.github/workflows/check.yml'), contents);
    }
    return spawnChild('/bin/bash', ['-euc', `fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }\n${block}`], {
      cwd: dir, encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
}
test('workflow check accepts no workflow folder', () => {
  assert.equal(workflowCheck().status, 0);
});
test('workflow check accepts full hashes with tags, including action subpaths', () => {
  assert.equal(workflowCheck(`steps:\n  - uses: owner/repo/path@${'a'.repeat(40)} # v4\n`).status, 0);
});
for (const reference of ['owner/repo@v4', `owner/repo@${'a'.repeat(39)} # v4`, `owner/repo@${'a'.repeat(40)}`]) {
  test(`workflow check rejects ${reference}`, () => {
    const result = workflowCheck(`steps:\n  - uses: ${reference}\n`);
    assert.equal(result.status, 1);
    assert.match(result.stderr, /gate: ERROR:/);
  });
}

test('skip paths only guard repository files', () => {
  assert.doesNotMatch(gate, /\bhave(?:_go)?\b|\bxll_ready\b/);
  for (const line of gate.split('\n').filter((line) => line.includes('SKIPPED:'))) {
    assert.match(line, /SKIPPED: (?:gnatformat|gnatcheck|gnatprove|no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present|qemu-aarch64 or aarch64-linux-gnu-gcc is not installed)/);
  }
});

test('Go lint waits for concurrent runners and limits CPU use', () => {
  const marker = 'step "Go: staticcheck and golangci-lint"';
  const start = gate.indexOf(marker);
  assert.ok(start >= 0, 'Go lint step is present');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.ok(end > start, 'Go lint step has a following step');
  const result = sandbox((dir) => {
    mkdirSync(join(dir, 'go'));
    stub(dir, 'staticcheck');
    stub(dir, 'golangci-lint', `if [[ "$*" != 'run --allow-serial-runners -j 2 ./...' ]]; then
  printf 'parallel golangci-lint is running\\n' >&2
  exit 3
fi`);
    return spawnChild('/bin/bash', ['-euc', gate.slice(start + marker.length, end)], {
      cwd: dir, env: { HOME: dir, PATH: join(dir, 'bin') }, encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('XLL links the GCC runtime without requiring an extra DLL', () => {
  const marker = 'step "XLL: cross build with -Werror"';
  const start = gate.indexOf(marker);
  assert.ok(start >= 0, 'XLL cross-build step is present');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.ok(end > start, 'XLL cross-build step has a following step');
  const result = sandbox((dir) => {
    stub(dir, 'cargo', "printf 'native-static-libs: -lkernel32\\n' >&2");
    stub(dir, 'xll-cc', `if [[ " $* " == *' -shared '* && " $* " != *' -static-libgcc '* ]]; then
  printf 'XLL requires an extra GCC runtime DLL\\n' >&2
  exit 1
fi`);
    return spawnChild('/bin/bash', ['-euc', `J='-j 2'; XLL_TARGET=windows; XLL_FLAGS=''; XLL_CC=xll-cc; XLL_SECONDS=0
${gate.slice(start + marker.length, end)}`], {
      cwd: dir, env: { HOME: dir, PATH: `${join(dir, 'bin')}:/usr/bin:/bin` },
      encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

function releaseCheck(change = () => {}) {
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  const start = gate.indexOf(marker);
  assert.ok(start >= 0, 'release file check is present');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.ok(end > start, 'release file check has a following step');
  return sandbox((dir) => {
    const files = {
      citation: readFileSync(join(root, 'CITATION.cff'), 'utf8'),
      zenodo: JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8')),
    };
    change(files);
    writeFileSync(join(dir, 'CITATION.cff'), files.citation);
    writeFileSync(join(dir, '.zenodo.json'), files.zenodoText ?? JSON.stringify(files.zenodo));
    return spawnChild('/bin/bash', ['-euc', gate.slice(start + marker.length, end)], {
      cwd: dir, encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
}

test('release files pass with empty owner fields', () => {
  const result = releaseCheck();
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

for (const field of ['doi', 'date-released', 'orcid']) {
  test(`CITATION.cff rejects filled ${field}`, () => {
    const result = releaseCheck((files) => { files.citation += `${field}: "filled"\n`; });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
for (const field of ['doi', 'publication_date', 'orcid', 'title', 'license']) {
  test(`.zenodo.json rejects invalid ${field}`, () => {
    const result = releaseCheck((files) => {
      if (field === 'orcid') files.zenodo.creators.push({ name: 'Example', orcid: 'filled' });
      else files.zenodo[field] = 'filled';
    });
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
test('CITATION.cff accepts explicitly empty owner fields', () => {
  const result = releaseCheck((files) => {
    files.citation += 'orcid: ""\ndoi: ""\ndate-released: ""\n';
  });
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('CITATION.cff rejects a filled author orcid', () => {
  const result = releaseCheck((files) => {
    files.citation = files.citation.replace('authors:\n', 'authors:\n  - orcid: "filled"\n');
  });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});
for (const field of ['cff-version', 'title', 'license']) {
  test(`CITATION.cff requires ${field}`, () => {
    const result = releaseCheck((files) => {
      files.citation = files.citation.split('\n').filter((line) => !line.startsWith(`${field}:`)).join('\n');
    });
    assert.equal(result.status, 1, result.stdout + result.stderr);
  });
}
test('.zenodo.json must parse as JSON', () => {
  const result = releaseCheck((files) => { files.zenodoText = '{'; });
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

function packageCheck(list, cargoBody) {
  const marker = 'step "crates.io package: file list and size"';
  const start = gate.indexOf(marker);
  assert.ok(start >= 0, 'crates.io package check is present');
  const end = gate.indexOf('\nstep ', start + marker.length);
  assert.ok(end > start, 'crates.io package check has a following step');
  return sandbox((dir) => {
    writeFileSync(join(dir, 'list.txt'), list.join('\n') + '\n');
    stub(dir, 'cargo', cargoBody ?? `[[ "$*" == 'package --list --allow-dirty --offline' ]] || exit 64
cat '${join(dir, 'list.txt')}'`);
    return spawnChild('/bin/bash', ['-euc', gate.slice(start + marker.length, end)], {
      cwd: dir, env: { ...process.env, PATH: `${join(dir, 'bin')}:${process.env.PATH}` },
      encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
}

function repositoryList() {
  const home = process.env.HOME ?? '';
  const result = spawnChild('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: root, env: { ...process.env, PATH: `${process.env.PATH}:${home}/.cargo/bin` },
    encoding: 'utf8', timeout: CHILD_LIMIT_MS,
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line !== '');
}

test('crates.io package passes with the file list of this repository', () => {
  const result = packageCheck(repositoryList());
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test('crates.io package rejects a path outside the include list and names it', () => {
  const result = packageCheck([...repositoryList(), 'tools/gate.sh']);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
});

test('crates.io package requires LICENSE-MIT', () => {
  const result = packageCheck(repositoryList().filter((path) => path !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required path missing from the package: LICENSE-MIT/);
});

test('crates.io package fails when cargo fails', () => {
  const result = packageCheck([], 'exit 1');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function releaseTrustCheck(workflow) {
  assert.doesNotMatch(workflow, /secrets\./);
  assert.equal(workflow.match(/CARGO_REGISTRY_TOKEN/g)?.length, 1);
  const [, check, publish] = workflow.split(/^  (?=check:|publish-crate:)/m);
  assert.ok(check.startsWith('check:') && publish.startsWith('publish-crate:'));
  assert.doesNotMatch(check, /id-token|environment:|tools\/gate\.sh/);
  assert.match(publish, /^    needs: check\n/m);
  assert.match(publish, /^    if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n/m);
  assert.match(publish, /^    environment: crates-io\n/m);
  assert.match(publish, /^      id-token: write\n/m);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v\d/);
  assert.match(publish, /- run: cargo publish --locked\n\s+if: steps\.exists\.outputs\.found == 'false'\n\s+env:\n\s+CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
}

test('release workflow publishes only from a v tag with trusted publishing', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  const [, check, publish] = workflow.split(/^  (?=check:|publish-crate:)/m);
  assert.ok(check.startsWith('check:') && publish.startsWith('publish-crate:'));
  releaseTrustCheck(workflow);
  assert.match(check, /cargo test --workspace --locked --release[\s\S]+cargo package --locked/);
  assert.match(publish, /id: exists[\s\S]+index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(workflow, /LIB_CRATE_INDEX_PATH: ri\/ce\/ricemath-conjunction/);
  const uses = workflow.match(/^\s*(?:- )?uses: .+$/gm);
  assert.ok(uses.length >= 4);
  for (const line of uses) assert.match(line, /@[0-9a-f]{40}( # \S+)?$/, line);
});

test('release workflow check fails when a secret, check-job id-token or the environment is added', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const stored = workflow.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}',
    'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(stored, workflow);
  assert.throws(() => releaseTrustCheck(stored));
  const moved = workflow.replace('      id-token: write\n', '')
    .replace('    runs-on: ubuntu-24.04\n    steps:', '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:');
  assert.notEqual(moved, workflow);
  assert.throws(() => releaseTrustCheck(moved));
  const noEnvironment = workflow.replace('    environment: crates-io\n', '');
  assert.notEqual(noEnvironment, workflow);
  assert.throws(() => releaseTrustCheck(noEnvironment));
});

test('CI runs setup, prerequisites and the gate on pushes and pull requests', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt\n\s+rustup default 1\.100\.1/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /rustup override set 1\.100\.1/);
  assert.match(workflow, /bash \.github\/workflows\/gate-setup\.sh[\s\S]+node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]+nice -n 10 tools\/gate\.sh/);
  assert.equal(workflowCheck(workflow).status, 0);
});

// Given each gate requirement, when setup runs, then its provider must be present.
const providers = {
  'c++': 'build-essential', cargo: 'toolchain', cc: 'build-essential',
  make: 'build-essential', rustc: 'toolchain',
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', 'g++': 'build-essential',
  gcc: 'build-essential', go: 'actions/setup-go', gofumpt: 'mvdan.cc/gofumpt@v0.8.0',
  goimports: 'golang.org/x/tools/cmd/goimports@v0.31.0',
  'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
  mh_lint: 'miss_hit==0.9.44', mh_metric: 'miss_hit==0.9.44', mh_style: 'miss_hit==0.9.44',
  mkoctfile: 'octave-dev', nm: 'binutils', node: 'actions/setup-node', octave: 'octave',
  perlcritic: 'libperl-critic-perl', perltidy: 'perltidy', R: 'r-base', Rscript: 'r-base',
  fpm: 'fortran-fpm', gfortran: 'gfortran', cobc: 'gnucobol', ruff: 'ruff==0.17.6',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck@v0.8.2', tsc: 'typescript@5.9.3',
  dotnet: 'dotnet-sdk-10.0', wine: 'wine', 'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
  maturin: 'maturin==1.16.0', eslint: 'eslint@9.39.5', prettier: 'prettier@3.10.1',
  gnat: 'gnat', gprbuild: 'gprbuild', 'libaunit-dev': 'libaunit-dev',
};
const modules = {
  pytest: 'pytest==9.2.0', venv: 'python3-venv', pip: 'python3-pip', 'Python headers': 'python3-dev',
  'FFI::Platypus': 'libffi-platypus-perl', 'Test2::V0': 'libtest2-suite-perl',
  'typescript-eslint': 'typescript-eslint@8.74.0', '@types/node': '@types/node@22.20.7',
};
// These programs are supplied by ubuntu-24.04. They need no extra installer.
const imageTools = ['bash', 'awk', 'basename', 'cmp', 'cp', 'diff', 'dirname', 'find',
  'perl', 'prove', 'podchecker', 'python3', 'rustup', 'git', 'gzip', 'sh', 'grep', 'mkdir', 'mktemp', 'nice', 'sed', 'sort', 'tail', 'tar'];

function repositoryLocks() {
  const result = spawnChild('git', ['ls-files', '-z', '--', 'Cargo.lock', '**/Cargo.lock'],
    { cwd: root, encoding: 'utf8', timeout: CHILD_LIMIT_MS });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\0').filter(Boolean);
}

function runSetup(setup, locks = repositoryLocks()) {
  return sandbox((dir) => {
    writeFileSync(join(dir, '.github/workflows/gate-setup.sh'), setup);
    for (const command of ['sudo', 'rustup', 'python3', 'go', 'npm', 'cargo']) {
      stub(dir, command, `printf '%s\\n' '${command}' "$*"`);
    }
    stub(dir, 'git', `printf '%s\\0' ${locks.map((path) => `'${path.replaceAll("'", "'\\''")}'`).join(' ')}`);
    return spawnChild('/bin/bash', ['.github/workflows/gate-setup.sh'], {
      cwd: dir, env: { HOME: dir, PATH: `${join(dir, 'bin')}:/usr/bin:/bin` },
      encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
}

function checkSetup(setup, workflows, locks = repositoryLocks()) {
  const result = runSetup(setup, locks);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  const installed = result.stdout + workflows;
  const missing = [];
  for (const [name, provider] of Object.entries({ ...providers, ...modules })) {
    if (!installed.split(/\s+/).some((word) => word === provider || word.startsWith(`${provider}@`))) {
      missing.push(`missing ${name} (provider ${provider})`);
    }
  }
  assert.equal(missing.length, 0, missing.join('\n'));
  for (const target of targets) assert.ok(installed.includes(target), `setup is missing ${target}`);
  for (const component of ['clippy', 'rustfmt']) {
    assert.ok(workflows.includes(component), `setup is missing ${component}`);
  }
  for (const lock of locks) {
    const manifest = lock.replace(/Cargo\.lock$/, 'Cargo.toml');
    assert.ok(result.stdout.includes(`cargo\nfetch --locked --manifest-path ${manifest}\n`),
      `setup does not fetch ${lock}`);
  }
}

for (const workflow of ['ci.yml']) {
  test(`${workflow} setup covers every gate prerequisite and lockfile`, () => {
    checkSetup(readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8'),
      readFileSync(join(root, '.github/workflows', workflow), 'utf8'));
  });
}

test('new gate tool must have a provider or belong to the image', () => {
  const required = gate.match(/for tool in ([\s\S]+?); do\n  require_tool/)[1]
    .replaceAll('\\', '').split(/\s+/).filter(Boolean);
  required.push(...[...gate.matchAll(/^require_tool (\S+)/gm)].map((match) => match[1]));
  required.push('maturin', 'podchecker', 'make', 'rustc');
  for (const tool of required) assert.ok(tool in providers || imageTools.includes(tool), tool);
  for (const target of gate.match(/TARGETS=\(([^)]+)\)/)[1].split(/\s+/)) {
    assert.ok(targets.includes(target), `uncovered Rust target ${target}`);
  }
});

for (const [name, provider] of Object.entries({ ...providers, ...modules })) {
  test(`removing the setup provider fails and names ${name}`, () => {
    // Given a removed provider, when prerequisites are checked, then the tool is named.
    const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
    const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
    assert.throws(() => checkSetup(setup.replaceAll(provider, 'removed'),
      workflow.replaceAll(provider, 'removed')), (error) => error.message.includes(`missing ${name} (`));
  });
}

test('setup check rejects a missing fetch for the independent pyo3 package', () => {
  // Given an unfetched pyo3 lock, when setup is checked, then its lockfile is named.
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const omitted = setup.replace('  cargo fetch --locked --manifest-path',
    '  [[ "$lock" != python/pyo3/Cargo.lock ]] || continue\n  cargo fetch --locked --manifest-path');
  assert.throws(() => checkSetup(omitted,
    readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8')),
  /setup does not fetch python\/pyo3\/Cargo.lock/);
});

test('setup fetches an added lockfile with spaces in its path', () => {
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  checkSetup(setup, readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8'),
    [...repositoryLocks(), 'extra crate/Cargo.lock']);
});

function wheelModuleCheck(member) {
  const step = gate.indexOf('step "Python: maturin wheel build');
  const marker = '\n  esac\n';
  const start = gate.indexOf(marker, step) + marker.length;
  const end = gate.indexOf('  # A fresh virtual environment', start);
  assert.ok(step >= 0 && start >= marker.length && end > start, 'wheel module check is present');
  return sandbox((dir) => {
    const wheel = join(dir, 'test.whl');
    const built = spawnChild('python3', ['-I', '-c', `
import sys
from zipfile import ZipFile
with ZipFile(sys.argv[1], 'w') as archive:
    archive.writestr(sys.argv[2], '')
    for index in range(2000):
        archive.writestr(f'pyrmathconjunction/data/{index:05d}.txt', '')
`, wheel, member], { encoding: 'utf8', timeout: CHILD_LIMIT_MS });
    assert.ifError(built.error);
    assert.equal(built.status, 0, built.stderr);
    return spawnChild('/bin/bash', ['-euo', 'pipefail', '-c',
      `WHEEL="$1"\nfail() { printf '%s\\n' "$*" >&2; exit 1; }\n${gate.slice(start, end)}`,
      'wheel-check', wheel], { encoding: 'utf8', timeout: CHILD_LIMIT_MS });
  });
}

test('wheel with the native module and a large directory passes without a broken pipe', () => {
  // Given a wheel with the native module before a large directory, when checked, then it passes.
  const result = wheelModuleCheck('pyrmathconjunction/_native_pyo3.abi3.so');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.equal(result.stderr, '');
});

for (const member of ['pyrmathconjunction/other.so', 'pyrmathconjunction/_native_pyo3Xabi3Xso']) {
  test(`wheel without the exact native module rejects ${member}`, () => {
    // Given a wheel without the exact module, when checked, then it reports the missing module.
    const result = wheelModuleCheck(member);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, /the wheel has no pyrmathconjunction\/_native_pyo3 module/);
  });
}


test('apt installs use the runner packages without recommendations', () => {
  // Given runner packages, when setup installs them, then it omits recommendations.
  const result = runSetup(readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8'));
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /sudo\napt-get update\n/);
  assert.match(result.stdout, /sudo\napt-get install -y --no-install-recommends /);
});
