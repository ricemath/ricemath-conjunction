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
  'x86_64-w64-mingw32-gcc', 'aarch64-linux-gnu-gcc', 'qemu-aarch64',
  'gnatformat', 'gnatcheck', 'gnatprove', 'gprbuild', 'gprls', 'javac', 'java',
  'javadoc', 'jar', 'maturin', 'gfortran', 'fpm', 'cobc', 'eslint', 'prettier',
  'dotnet', 'kotlinc', 'php', 'swift', 'gofmt', 'podchecker', 'pkg-config',
  'rustc',
  'cat', 'rm', 'make', 'bash', 'sh', 'git', 'awk', 'sed', 'grep', 'find', 'sort', 'head', 'tail', 'cmp', 'diff', 'cp', 'mkdir', 'mktemp', 'tar', 'uname', 'readlink', 'tee', 'cut', 'touch', 'env', 'basename', 'dirname',
];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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

function runGate({ missingTool, missingTarget, rustupFails, missingModule, missingComponent, missingPackage, missingLibrary, reviewBase, commandString, missingTools = [], missingTargets = [] } = {}) {
  return sandbox((dir) => {
    for (const tool of tools) {
      if (tool !== missingTool && !missingTools.includes(tool)) stub(dir, tool);
    }
    for (const name of ['@types/node', 'typescript-eslint']) {
      if (name !== missingPackage) mkdirSync(join(dir, 'js-tools/node_modules', name), { recursive: true });
    }
    if (missingTool !== 'dirname') stub(dir, 'dirname', 'printf "%s\\n" "${1%/*}"');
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
printf '%s\\n' ${targets.filter((target) => target !== missingTarget && !missingTargets.includes(target)).join(' ')}`);
    }
    if (missingLibrary) stub(dir, 'gprls', 'exit 1');
    if (missingModule) {
      const tool = ['pytest', 'pip', 'venv'].includes(missingModule) ? 'python3' :
        ['testthat', 'codetools'].includes(missingModule) ? 'Rscript' : 'perl';
      stub(dir, tool, `[[ "$*" != *'${missingModule}'* ]]`);
    }
    return spawnChild('/bin/bash', commandString ? ['-c', gate, 'tools/gate.sh'] : ['tools/gate.sh'], {
      cwd: dir,
      env: {
        HOME: dir,
        PATH: join(dir, 'bin'),
        RICEMATH_JS_TOOLS: join(dir, 'js-tools'),
        RUSTUP_TOOLCHAIN: 'pinned',
        ...(reviewBase ? { SKYBUILD_REVIEW_BASE: 'base' } : {}),
      },
      encoding: 'utf8',
      timeout: CHILD_LIMIT_MS,
    });
  });
}

function assertFailure(result, message, beforeCargo = false) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`MISSING TOOL: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
  if (beforeCargo) assert.doesNotMatch(result.stdout + result.stderr, /== cargo/);
}

test('complete prerequisites reach the first build command', () => {
  const result = runGate();
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /MISSING TOOL:|gate: ERROR:|SKIPPED|GATE GREEN/);
});

test('prerequisites also work when scoped gate text runs with bash -c', () => {
  const result = runGate({ commandString: true });
  assert.ifError(result.error);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => {
    assertFailure(runGate({ missingTool: tool }), tool, true);
  });
}
for (const target of targets) {
  test(`missing Rust target ${target}`, () => {
    assertFailure(runGate({ missingTarget: target }),
      target);
  });
}
test('rustup failure has a distinct diagnostic', () => {
  assertFailure(runGate({ rustupFails: true }), 'Rust targets (rustup target list --installed failed)');
});
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest', 'pip', 'venv', 'testthat', 'codetools']) {
  test(`missing module ${module}`, () => {
    assertFailure(runGate({ missingModule: module }),
      module);
  });
}
for (const component of ['fmt', 'clippy']) {
  test(`missing Rust component ${component}`, () => {
    assertFailure(runGate({ missingComponent: component }),
      component === 'fmt' ? 'rustfmt' : 'clippy');
  });
}


for (const name of ['@types/node', 'typescript-eslint']) {
  test(`missing JavaScript package ${name}`, () => {
    assertFailure(runGate({ missingPackage: name }), name, true);
  });
}
test('missing AUnit fails before builds', () => {
  assertFailure(runGate({ missingLibrary: true }), 'AUnit', true);
});
test('missing dependencies fail before scoped gate dispatch', () => {
  assertFailure(runGate({ missingTool: 'node', reviewBase: true }), 'node', true);
});

for (const [language, compiler, secondary] of [
  ['kotlin', 'kotlinc', 'javac'], ['php', 'php', 'python3'],
  ['swift', 'swift', 'cargo'], ['vb', 'dotnet', 'cargo'],
]) {
  for (const missing of [compiler, secondary]) {
    test(`${language} standalone gate fails when ${missing} is missing`, () => {
      const result = sandbox((dir) => {
        mkdirSync(join(dir, language));
        copyFileSync(join(root, language, 'gate.sh'), join(dir, language, 'gate.sh'));
        for (const name of [compiler, 'javac', 'java', 'python3', 'cargo']) {
          if (name !== missing) stub(dir, name);
        }
        stub(dir, 'dirname', 'printf "%s\\n" "${1%/*}"');
        return spawnChild('/bin/bash', [`${language}/gate.sh`], {
          cwd: dir, env: { HOME: dir, PATH: join(dir, 'bin') },
          encoding: 'utf8', timeout: CHILD_LIMIT_MS,
        });
      });
      assertFailure(result, missing, true);
    });
  }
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

test('missing tools are reported together before any build', () => {
  const result = runGate({ missingTools: ['cc', 'node', 'swift'] });
  for (const name of ['cc', 'node', 'swift']) assertFailure(result, name, true);
});

test('one preflight reports missing commands, targets, modules, components and packages', () => {
  const result = runGate({
    missingTools: ['cc', 'swift'], missingTarget: targets[0], missingModule: 'pytest',
    missingComponent: 'fmt', missingPackage: '@types/node', missingLibrary: true,
  });
  for (const name of ['cc', 'swift', targets[0], 'pytest', 'rustfmt', '@types/node', 'AUnit']) {
    assertFailure(result, name, true);
  }
});

test('missing Rust targets are reported together', () => {
  const result = runGate({ missingTargets: targets });
  for (const name of targets) assertFailure(result, name, true);
});

test('gate scripts contain no missing dependency skip', () => {
  for (const file of ['tools/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
    assert.doesNotMatch(readFileSync(join(root, file), 'utf8'), /SKIPPED/);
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

test('CI runs setup, prerequisites and the gate in the shared image on pushes and pull requests', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.match(workflow, /bash \.github\/workflows\/gate-setup\.sh[\s\S]+node --test \.github\/workflows\/gate-prerequisites\.mjs[\s\S]+nice -n 10 tools\/gate\.sh/);
  assert.equal(workflowCheck(workflow).status, 0);
});

test('gate job uses the shared image by its sha256 digest', () => {
  // Given the gate job, when CI is checked, then it runs in the pinned ricemath-gate digest.
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:5557d1f9c22cd1d53578b69a0788a82005e1a154366be87cf82aa0eedaad706c\n/m);
  assert.doesNotMatch(workflow, /ricemath-gate:(?!.*@sha256)/);
});

test('gate checkout has full history and the safe.directory line', () => {
  // Given the gate job, when CI is checked, then the checkout keeps full history and trusts the workspace.
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n\s+with:\n\s+fetch-depth: 0\n/);
  assert.match(workflow, /- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\n/);
});

test('gate job installs no tool or language itself', () => {
  // Given the gate job, when CI is checked, then the image supplies every tool and no install step runs.
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.doesNotMatch(workflow, /rustup toolchain install|rustup default|rustup override|setup-node|setup-go|dtolnay|apt-get|npm install|pip install/);
});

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
    stub(dir, 'git', `printf '%s\\n' ${locks.map((path) => `'${path.replaceAll("'", "'\\''")}'`).join(' ')}`);
    return spawnChild('/bin/bash', ['.github/workflows/gate-setup.sh'], {
      cwd: dir, env: { HOME: dir, PATH: `${join(dir, 'bin')}:/usr/bin:/bin` },
      encoding: 'utf8', timeout: CHILD_LIMIT_MS,
    });
  });
}

// Checks that setup fetches each lockfile's crates and that no tool is installed by it.
function checkSetup(setup, locks = repositoryLocks()) {
  const result = runSetup(setup, locks);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const lock of locks) {
    const manifest = `${dirname(lock)}/Cargo.toml`;
    assert.ok(result.stdout.includes(`cargo\nfetch --locked --manifest-path ${manifest}\n`),
      `setup does not fetch ${lock}`);
  }
  for (const line of result.stdout.split('\n').filter(Boolean)) {
    assert.ok(line === 'cargo' || line.startsWith('fetch --locked --manifest-path '),
      `setup runs something other than cargo fetch: ${line}`);
  }
}

test('setup fetches the crates of every tracked Cargo.lock', () => {
  // Given every tracked lockfile, when setup runs, then each one is fetched offline-ready.
  checkSetup(readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8'));
});

test('setup installs no tool and runs no package manager', () => {
  // Given the shared image, when setup runs, then no apt, rustup, npm, pip, go or sudo command runs.
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  assert.doesNotMatch(setup, /\b(sudo|apt-get|rustup|npm|pip|python3|go install|go get|install)\b/);
  const result = runSetup(setup);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.doesNotMatch(result.stdout, /^(sudo|rustup|python3|go|npm)\b/m);
});

test('setup check rejects a missing fetch for the independent pyo3 package', () => {
  // Given an unfetched pyo3 lock, when setup is checked, then its lockfile is named.
  const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
  const omitted = setup.replace('  cargo fetch --locked --manifest-path',
    '  [[ "$lock" != python/pyo3/Cargo.lock ]] || continue\n  cargo fetch --locked --manifest-path');
  assert.throws(() => checkSetup(omitted),
    /setup does not fetch python\/pyo3\/Cargo.lock/);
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


test('gate tools are listed in the missing-tool cases', () => {
  // Given the tools that tools/gate.sh requires, when the gate is checked, then each one has a missing-tool case.
  const required = gate.match(/^require_tools ([\s\S]+?) \|\| exit 1/m)[1]
    .replaceAll('\\', '').split(/\s+/).filter(Boolean);
  for (const tool of required) assert.ok(tools.includes(tool), `missing-tool case for ${tool}`);
});
