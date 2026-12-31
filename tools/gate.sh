#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
# The repository toolchain file selects the compiler and its installed targets.
unset RUSTUP_TOOLCHAIN
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "${0%/*}/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
missing_tool() { printf 'MISSING TOOL: %s\n' "$*" >&2; }
require_tool() { command -v "$1" >/dev/null 2>&1 || { missing_tool "$1"; exit 1; }; }
# The toolchain file can select a compiler copy that omits a target another
# copy of the same compiler already has. Build with that copy; a target that
# is absent from every copy of this compiler still fails in require_tools.
select_same_compiler_with_targets() {
  local active_installed active_hash tc_line tc other_hash other_installed target ok missing
  active_installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  missing=0
  for target in "$@"; do
    case $'\n'"$active_installed"$'\n' in
      *$'\n'"$target"$'\n'*) ;;
      *) missing=1 ;;
    esac
  done
  if [ "$missing" -eq 0 ]; then
    return 0
  fi
  active_hash=$(rustc --version --verbose 2>/dev/null | sed -n 's/^commit-hash: //p' || true)
  if [ -z "$active_hash" ]; then
    return 0
  fi
  while read -r tc_line; do
    tc=${tc_line%% *}
    if [ -z "$tc" ]; then
      continue
    fi
    other_hash=$(rustup run "$tc" rustc --version --verbose 2>/dev/null | sed -n 's/^commit-hash: //p' || true)
    if [ "$other_hash" != "$active_hash" ]; then
      continue
    fi
    other_installed=$(rustup "+$tc" target list --installed 2>/dev/null || true)
    ok=1
    for target in "$@"; do
      case $'\n'"$other_installed"$'\n' in
        *$'\n'"$target"$'\n'*) ;;
        *) ok=0 ;;
      esac
    done
    if [ "$ok" -eq 1 ]; then
      export RUSTUP_TOOLCHAIN="$tc"
      return 0
    fi
  done < <(rustup toolchain list 2>/dev/null || true)
}

# Check every dependency before generating files or starting any build. Keep checking
# after a failure so one invocation names everything that needs to be installed.
require_tools() {
  local missing=0 tool target installed module component package
  for tool in "$@"; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      missing_tool "$tool"
      missing=1
    fi
  done
  if command -v rustup >/dev/null 2>&1; then
    if installed=$(rustup target list --installed); then
      select_same_compiler_with_targets "${TARGETS[@]}"
      installed=$(rustup target list --installed) || {
        missing_tool "Rust targets (rustup target list --installed failed)"
        return 1
      }
      for target in "${TARGETS[@]}"; do
        case $'\n'"$installed"$'\n' in
          *$'\n'"$target"$'\n'*) ;;
          *) missing_tool "$target"; missing=1 ;;
        esac
      done
    else
      missing_tool "Rust targets (rustup target list --installed failed)"
      missing=1
    fi
  fi
  if command -v perl >/dev/null 2>&1; then
    for module in FFI::Platypus Test2::V0; do
      perl -M"$module" -e1 2>/dev/null || { missing_tool "$module"; missing=1; }
    done
  fi
  if command -v python3 >/dev/null 2>&1; then
    for module in pytest pip venv; do
      python3 -c "import $module" 2>/dev/null || { missing_tool "$module"; missing=1; }
    done
  fi
  if command -v Rscript >/dev/null 2>&1; then
    for package in testthat codetools; do
      Rscript -e "library($package)" >/dev/null 2>&1 || { missing_tool "$package"; missing=1; }
    done
  fi
  if command -v cargo >/dev/null 2>&1; then
    for component in fmt clippy; do
      cargo "$component" --version >/dev/null 2>&1 || {
        missing_tool "${component/fmt/rustfmt}"; missing=1;
      }
    done
  fi
  if command -v gprls >/dev/null 2>&1; then
    gprls -P aunit >/dev/null 2>&1 || { missing_tool AUnit; missing=1; }
  fi
  for package in @types/node typescript-eslint; do
    [ -d "$JS_TOOLS/node_modules/$package" ] || { missing_tool "$package"; missing=1; }
  done
  [ "$missing" -eq 0 ]
}

# Use the same search paths here and in the steps that consume these tools.
export PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
TARGETS=(aarch64-unknown-linux-gnu thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu)
require_tools c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint \
  mh_lint mh_metric mh_style mkoctfile nm node octave perl perlcritic perltidy prove \
  python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc \
  aarch64-linux-gnu-gcc qemu-aarch64 gnatformat gnatcheck gnatprove gprbuild gprls \
  javac java javadoc jar maturin gfortran fpm cobc eslint prettier dotnet kotlinc php swift \
  gofmt podchecker pkg-config rustc \
  cat rm make bash sh git awk sed grep find sort head tail cmp diff cp mkdir mktemp tar uname readlink tee cut touch env basename dirname || exit 1

# A review names the base commit of the change: the steps of the languages that the change does not
# touch are left out first. When a step of this shorter gate fails, the whole gate decides.
if [ "$#" -eq 0 ] && [ -n "${SKYBUILD_REVIEW_BASE:-}" ]; then
  mkdir -p target
  if python3 -I tools/gate_scope.py target/gate-scoped.sh; then
    SCOPED=$(cat target/gate-scoped.sh)
    if env -u SKYBUILD_REVIEW_BASE bash -c "$SCOPED" "$PWD/tools/gate.sh"; then exit 0; fi
    printf '\n== A step of the shorter gate failed: the whole gate runs now\n'
  fi
  unset SKYBUILD_REVIEW_BASE
fi

python3 -I tools/parts.py --write
python3 -I tools/parts.py --check
python3 -I tools/bibliography.py --write
step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "workflow actions are pinned by full commit hash"
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      [[ "$line" =~ ^[[:space:]]*(-[[:space:]]*)?uses:[[:space:]]+[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_.-]+)*@[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]]+([[:space:]].*)?$ ]] || fail "$workflow: workflow actions must use a full commit hash and a tag comment"
    fi
  done < "$workflow"
done

# wheels.yml publishes to PyPI only on a py-v* tag: trigger, publish job, version check, OIDC scope, environment.
# Returns 1 (with a message) when a wheels.yml breaks the publish rules. Bash only: it runs where grep is absent.
check_publish_workflow() {
  local wf="$1" line in_pub=0 pub="" has_trig=0 has_wd=0 has_pub=0 idt=0
  local ok_needs=0 ok_if=0 ok_env=0 ok_url=0 ok_pypa=0 ok_pyproject=0 ok_pattern=0
  while IFS= read -r line || [ -n "$line" ]; do
    if [[ $line == *'tags:'*'"v*"'* ]]; then echo "$wf: a v* tag trigger must not start the wheel workflow" >&2; return 1; fi
    if [[ $line == '    tags: ["py-v*"]' ]]; then has_trig=1; fi
    if [[ $line == '  workflow_dispatch:' ]]; then has_wd=1; fi
    if [[ $line == '  publish:' ]]; then has_pub=1; in_pub=1; fi
    if [[ $line == *'id-token: write'* ]]; then idt=$((idt + 1)); fi
    if (( in_pub )); then
      pub+="$line"$'\n'
      if [[ $line == '    needs: wheels' ]]; then ok_needs=1; fi
      if [[ $line == "    if: startsWith(github.ref, 'refs/tags/py-v')" ]]; then ok_if=1; fi
      if [[ $line == '      name: pypi' ]]; then ok_env=1; fi
      if [[ $line == '      url: https://pypi.org/p/pyrmathconjunction' ]]; then ok_url=1; fi
      if [[ $line == *'uses: pypa/gh-action-pypi-publish@'* ]]; then ok_pypa=1; fi
      if [[ $line == *'python/pyproject.toml'* ]]; then ok_pyproject=1; fi
      if [[ $line == *'pattern: wheels-*'* ]]; then ok_pattern=1; fi
      if [[ $line == *'secrets.'* || $line == *TOKEN* || $line == *PASSWORD* ]]; then echo "$wf: publish must use no token or secret" >&2; return 1; fi
    fi
    if [[ $line =~ ^[[:space:]]*(-[[:space:]]*)?uses: ]]; then
      if ! [[ $line =~ @[[:xdigit:]]{40}[[:space:]]+\#[[:space:]]+[^[:space:]]+ ]]; then echo "$wf: unpinned action: $line" >&2; return 1; fi
    fi
  done < "$wf"
  (( has_trig )) || { echo "$wf: the trigger must be tags py-v* only" >&2; return 1; }
  (( has_wd )) || { echo "$wf: workflow_dispatch is required" >&2; return 1; }
  (( has_pub )) || { echo "$wf: the publish job is missing" >&2; return 1; }
  (( ok_needs )) || { echo "$wf: publish must need the build job" >&2; return 1; }
  (( ok_if )) || { echo "$wf: publish must run only on py-v tags" >&2; return 1; }
  (( ok_env )) || { echo "$wf: publish must use environment pypi" >&2; return 1; }
  (( ok_url )) || { echo "$wf: the environment url must name pyrmathconjunction" >&2; return 1; }
  (( ok_pypa )) || { echo "$wf: publish must use pypa/gh-action-pypi-publish" >&2; return 1; }
  (( ok_pyproject )) || { echo "$wf: publish must check the version against python/pyproject.toml" >&2; return 1; }
  (( ok_pattern )) || { echo "$wf: publish must download the wheels-* artifacts" >&2; return 1; }
  (( idt == 1 )) || { echo "$wf: id-token: write must appear exactly once" >&2; return 1; }
  [[ $pub == *'id-token: write'* ]] || { echo "$wf: id-token: write must be in the publish job" >&2; return 1; }
  return 0
}

step "wheels.yml publishes to PyPI on py-v* tags only (standard-library check)"
check_publish_workflow .github/workflows/wheels.yml || fail "wheels.yml publish rules are broken"
# Builtins only (no mktemp, no rm): the gate tests run this step with a stub-only PATH.
no_pub_wf=
unpinned_wf=
line=
while IFS= read -r line || [ -n "$line" ]; do
  [[ $line == '  publish:' ]] && break
  no_pub_wf+="$line"$'\n'
done < .github/workflows/wheels.yml
if check_publish_workflow <(printf '%s' "$no_pub_wf") 2>/dev/null; then fail "publish check accepted a wheels.yml without the publish job"; fi
while IFS= read -r line || [ -n "$line" ]; do
  unpinned_wf+="${line/pypa\/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3/pypa\/gh-action-pypi-publish@v1}"$'\n'
done < .github/workflows/wheels.yml
if check_publish_workflow <(printf '%s' "$unpinned_wf") 2>/dev/null; then fail "publish check accepted an unpinned action"; fi

step "action pins: no known-bad publish pin, every uses: line has a full commit hash (standard-library check)"
python3 -I tools/check_action_pins.py --self-test
python3 -I tools/check_action_pins.py .github/workflows

step "npm workflow: publish only on npm-v tags from environment npm (standard-library check)"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "workflows name no retired macOS runner (macos-13, macos-14)"
retired_line=
for wf in .github/workflows/*.yml; do
  while IFS= read -r retired_line || [ -n "$retired_line" ]; do
    if [[ $retired_line == *macos-13* || $retired_line == *macos-14* ]]; then
      fail "$wf names a retired macOS runner (use macos-15-intel or macos-15): $retired_line"
    fi
  done < "$wf"
done

step "version: python/pyproject.toml equals the root Cargo.toml"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit(f"release files: {message}")


# CFF uses plain or quoted scalars here; inspect every occurrence, including authors.
fields = {}
for line in Path("CITATION.cff").read_text(encoding="utf-8").splitlines():
    match = re.fullmatch(r'\s*(?:-\s+)?([\w-]+):\s*(.*?)\s*', line)
    if match:
        key, value = match.groups()
        fields.setdefault(key, []).append(value)

require(fields.get("cff-version") == ["1.2.0"], "CFF version must be 1.2.0")
require(fields.get("license") == ['"MIT OR Apache-2.0"'], "invalid CFF license")
titles = fields.get("title", [])
require(len(titles) == 1 and bool(titles[0]), "CFF title is required")
title = titles[0]
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(bool(title), "CFF title is required")
for key in ("orcid", "doi", "date-released"):
    require(all(value == '""' for value in fields.get(key, [])), f"CFF {key} must be empty")

zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(zenodo.get("title") == title, "titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", "invalid Zenodo license")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", f"Zenodo {key} must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), "Zenodo creators are required")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

LIMIT = 5000000
ROOT_FILES = (
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
)
PREFIXES = ("src/", "tests/", "examples/", "benches/")
# The extra paths of the include list in Cargo.toml; a path that ends in "/" is a folder.
EXTRA = (
    "docs/guide/", "docs/sverif/report.md", "tools/lint/check_fn_docs.py", "PLAN.md", "spec/",
    "docs/validation-report.json", "docs/c-api.md", "docs/excel.md", "docs/excel-xll.md",
    "docs/go.md", "docs/matlab.md", "docs/perl.md", "docs/python.md", "docs/wasm.md",
    "docs/benchmarks.md",
)
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")


def fail(message):
    raise SystemExit(f"crates.io package: {message}")


def allowed(path):
    if path in ROOT_FILES or path.startswith(PREFIXES):
        return True
    return any(path == extra or (extra.endswith("/") and path.startswith(extra)) for extra in EXTRA)


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    fail(f"cargo package --list failed ({result.returncode}): {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    if not allowed(path):
        fail(f"path not allowed in the package: {path}")
for path in REQUIRED:
    if path not in paths:
        fail(f"required path missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    fail(f"archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: tests run from the unpacked package"
python3 -I - <<'PY'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

repo = os.getcwd()
target_dir = os.path.join(repo, "target", "package-test")
# ricemath-core 0.1.3 is not on crates.io yet and cargo ignores [patch.crates-io] of a package:
# give the patch on the command line (this stands in for the registry copy, for this test only).
patch = 'patch.crates-io.ricemath-core.path="%s"' % os.path.join(repo, "vendor", "generated", "num-core")
pack = subprocess.run(
    ["cargo", "package", "--no-verify", "--allow-dirty", "--offline", "--config", patch],
    capture_output=True, text=True, check=False,
)
if pack.returncode != 0:
    raise SystemExit(f"package test: cargo package failed ({pack.returncode}): {pack.stderr.strip()}")
base = os.environ.get("CARGO_TARGET_DIR") or os.path.join(repo, "target")
tmp = tempfile.mkdtemp(prefix="pkgtest-")
try:
    crates = glob.glob(os.path.join(base, "package", "ricemath-conjunction-*.crate"))
    if len(crates) != 1:
        raise SystemExit(f"package test: expected exactly one .crate file, found {len(crates)}")
    with tarfile.open(crates[0], "r:gz") as tar:
        tar.extractall(tmp, filter="data")
    unpacked = glob.glob(os.path.join(tmp, "ricemath-conjunction-*"))
    if len(unpacked) != 1:
        raise SystemExit("package test: the crate file has no single top folder")
    # A PATH with links to the build tools, and scripts that stand in for python3, node and git.
    bin_dir = os.path.join(tmp, "bin")
    os.mkdir(bin_dir)
    for tool in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(tool)
        if found:
            os.symlink(found, os.path.join(bin_dir, tool))
    for tool in ("python3", "node", "git"):
        script = os.path.join(bin_dir, tool)
        with open(script, "w") as handle:
            handle.write(f"#!/bin/sh\necho '{tool} is not available in the package test' >&2\nexit 127\n")
        os.chmod(script, 0o755)
    env = dict(os.environ, PATH=bin_dir, CARGO_TARGET_DIR=target_dir)
    env.pop("RICEMATH_REPO_TESTS", None)
    # The target folder is shared between runs, and a test binary keeps the path of the folder it was
    # built in (CARGO_MANIFEST_DIR). Remove the artifacts of the package itself so each run builds again here.
    clean = subprocess.run(
        [os.path.join(bin_dir, "cargo"), "clean", "--offline", "-p", "ricemath-conjunction", "--config", patch],
        cwd=unpacked[0], env=env, capture_output=True, text=True, check=False,
    )
    if clean.returncode != 0:
        raise SystemExit(f"package test: cargo clean failed ({clean.returncode}): {clean.stderr.strip()}")
    run = subprocess.run(
        [os.path.join(bin_dir, "cargo"), "test", "--offline", "--config", patch],
        cwd=unpacked[0], env=env, capture_output=True, text=True, check=False,
    )
    if run.returncode != 0:
        sys.stdout.write(run.stdout)
        sys.stdout.write(run.stderr)
        raise SystemExit(f"package test: cargo test failed ({run.returncode})")
    total = sum(int(n) for n in re.findall(r"test result: ok\. (\d+) passed", run.stdout))
    print(f"package test: {total} tests passed in the unpacked package")
    if total == 0:
        raise SystemExit("package test: no test ran")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
PY

step "vendored shared number crate matches its SNAPSHOT (standard-library check)"
python3 -I tools/check_core_snapshot.py --self-test
python3 -I tools/check_core_snapshot.py

step "NOTICE carries the licence texts of the compiled crates (standard-library check)"
python3 -I tools/third_party_notices.py --check

step "NOTICE copies in go/, python/ and the npm and C packages equal the root file"
if [[ -d python ]]; then /usr/bin/cp LICENSE-MIT LICENSE-APACHE NOTICE python/; fi
for copy in go/NOTICE python/NOTICE; do
  [[ -f "$copy" ]] || continue
  /usr/bin/cmp -s NOTICE "$copy" || { echo "$copy differs from NOTICE"; exit 1; }
done
if [[ -f .github/workflows/c-release.yml ]]; then
  /usr/bin/grep -q 'cp LICENSE-MIT LICENSE-APACHE NOTICE' .github/workflows/c-release.yml
fi
if [[ -f wasm/js/package.json ]]; then
  /usr/bin/grep -q '"NOTICE"' wasm/js/package.json
fi

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "bibliography register: sources and methods of the public functions (standard-library check)"
python3 -I tools/bibliography.py --check

step "public function rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "user pages: plain words, footer, banned text (standard-library check)"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "user text: no plan rows, no task names in pages, citations or doc comments (standard-library check)"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "No C files to check"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "No JavaScript files to check"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo clippy and test --features simd (AVX2 kernels)"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd --test batch

step "ARM64 NEON kernels: clippy and batch tests under qemu-aarch64"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
if command -v qemu-aarch64 >/dev/null 2>&1 && command -v aarch64-linux-gnu-gcc >/dev/null 2>&1; then
  CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
    CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
    cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
else
  require_tool qemu-aarch64
  require_tool aarch64-linux-gnu-gcc
fi

step "validation report matches committed output"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --self-test
python3 -I tools/gen_capi.py --check
python3 -I tools/gen_capi_uncertain.py --check
python3 -I tools/gen_cobol_uncertain.py --check
python3 -I tools/check_scope_header.py --self-test
python3 -I tools/check_scope_header.py

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-conjunction-capi
mkdir -p target/capi

step "C library: header names equal the exported symbols"
sed -n 's/^[^;]* \(rm_conjunction_[a-z0-9_]*\)(.*/\1/p' capi/include/ricemath_conjunction.h capi/include/ricemath_conjunction_uncertain.h capi/include/ricemath_conjunction_numbers.h | LC_ALL=C sort > target/capi/header-symbols.txt
nm -D --defined-only target/release/libricemath_conjunction_capi.so | awk '$3 ~ /^rm_conjunction_/ { print $3 }' | LC_ALL=C sort > target/capi/library-symbols.txt
diff -u target/capi/header-symbols.txt target/capi/library-symbols.txt

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/propagate.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/capi/propagate
target/capi/propagate tests/data/uncertain_reference.tsv
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/geometry.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/capi/geometry
target/capi/geometry tests/data/uncertain_geometry.tsv

step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-conjunction-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_conjunction_capi -o target/capi/example-shared
awk '/^<!-- expected output of capi\/examples\/example.c -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH="$PWD/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "C library: parts list and pkg-config file"
sbom_dir=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-conjunction-capi "$sbom_dir/capi.cdx.json"
test -s "$sbom_dir/capi.cdx.json"
mkdir -p "$sbom_dir/pkg/include" "$sbom_dir/pkg/lib"
cp capi/include/*.h "$sbom_dir/pkg/include/"
cp target/release/libricemath_conjunction_capi.so "$sbom_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$sbom_dir/pkg" ricemath_conjunction_capi
PKG_CONFIG_PATH="$sbom_dir/pkg/lib/pkgconfig" cc -std=c99 $(PKG_CONFIG_PATH="$sbom_dir/pkg/lib/pkgconfig" pkg-config --cflags ricemath_conjunction_capi) capi/examples/example.c $(PKG_CONFIG_PATH="$sbom_dir/pkg/lib/pkgconfig" pkg-config --libs ricemath_conjunction_capi) -o "$sbom_dir/example"
LD_LIBRARY_PATH="$sbom_dir/pkg/lib" "$sbom_dir/example" > "$sbom_dir/example.actual"
diff -u target/capi/example.expected "$sbom_dir/example.actual"

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath RICEMATH_REPO_TESTS=1

step "Java: required JDK tools, release 22, header coverage, replay, loader and page"
for tool in javac java javadoc jar; do
  require_tool "$tool"
done
mkdir -p target/java/classes
javac --release 22 -Xlint:all -Werror -d target/java/classes java/src/main/java/com/ricemath/conjunction/*.java java/src/test/java/com/ricemath/conjunction/*.java
java --enable-native-access=ALL-UNNAMED -Dricemath.conjunction.lib="$PWD/target/release/libricemath_conjunction_capi.so" -cp target/java/classes com.ricemath.conjunction.BindingTest
node --test java/tests/pages-and-loader.mjs
javadoc --release 22 -Xdoclint:all -Werror -quiet -d target/java/javadoc java/src/main/java/com/ricemath/conjunction/*.java

step "Java: jar with the library, replay from the jar, pom.xml and Cargo.toml version"
rm -rf target/java/jar-root target/java/jar-tests
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) java_platform=linux-x86_64 ;;
  Linux-aarch64) java_platform=linux-aarch64 ;;
  Darwin-x86_64) java_platform=macos-x86_64 ;;
  Darwin-arm64) java_platform=macos-aarch64 ;;
  *) fail "no Java platform folder for this host" ;;
esac
mkdir -p "target/java/jar-root/native/$java_platform" target/java/jar-tests
cp -R target/java/classes/com target/java/jar-root/
find target/java/jar-root/com -name 'BindingTest*.class' -delete
cp target/release/libricemath_conjunction_capi.so "target/java/jar-root/native/$java_platform/"
jar --create --file target/java/conjunction-platform.jar -C target/java/jar-root .
javac --release 22 -Xlint:all -Werror -cp target/java/conjunction-platform.jar -d target/java/jar-tests java/src/test/java/com/ricemath/conjunction/*.java
env -u RICEMATH_CONJUNCTION_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS -u LD_LIBRARY_PATH \
  java --enable-native-access=ALL-UNNAMED -cp target/java/conjunction-platform.jar:target/java/jar-tests com.ricemath.conjunction.BindingTest
python3 - <<'PY'
import re
import xml.etree.ElementTree as ET
ns = '{http://maven.apache.org/POM/4.0.0}'
root = ET.parse('java/pom.xml').getroot()
def text(tag):
    node = root.find(ns + tag)
    assert node is not None and node.text and node.text.strip(), 'pom.xml lacks ' + tag
    return node.text.strip()
for tag in ('groupId', 'artifactId', 'version', 'name', 'description', 'url'):
    text(tag)
assert text('groupId') == 'com.ricemath' and text('artifactId') == 'ricemath-conjunction'
assert len(root.findall(ns + 'licenses/' + ns + 'license')) == 2
assert root.find(ns + 'developers/' + ns + 'developer') is not None
assert root.find(ns + 'scm/' + ns + 'url') is not None
assert root.find(ns + 'dependencies') is None
cargo = re.search(r'^version = "([^"]+)"', open('Cargo.toml').read(), re.M).group(1)
assert text('version') == cargo, 'pom.xml version differs from Cargo.toml'
PY

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || exit 1
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for copy in go/testdata/fixtures/*; do
  original="tests/fixtures/$(basename "$copy")"
  cmp -s "$copy" "$original" || fail "$copy differs from $original"
done

step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done

step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --allow-serial-runners -j 2 ./...)

step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
go_alone=$(mktemp -d)
go_archive=$(mktemp)
git archive --format=tar HEAD go > "$go_archive"
tar -xf "$go_archive" -C "$go_alone"
(
  cd "$go_alone/go"
  unset RICEMATH_REPO_TESTS
  # An archive has no VCS metadata; its builds must not inspect a surrounding checkout.
  export GOFLAGS="$GOFLAGS -buildvcs=false"
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/conjunction
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)
test -n "$go_alone" && find "$go_alone" -delete

export RICEMATH_ADA_OBJ="$PWD/target/ada"

step "Ada: build with warnings as errors (ada/)"
require_tool gprbuild
gprbuild -q -p -P ada/ricemath_conjunction.gpr

step "Ada: version of ada/alire.toml and the Ada constant equal Cargo.toml"
cargo_version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
grep -qx "version = \"$cargo_version\"" ada/alire.toml || fail "ada/alire.toml version differs from Cargo.toml"
grep -q "Version : constant String := \"$cargo_version\";" ada/src/ricemath_conjunction.ads || fail "Ada Version differs from Cargo.toml"

step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_conjunction.gpr
else
  require_tool gnatformat
fi

step "Ada: gnatcheck"
# The installed gnatcheck is not on the default PATH; use it when the folder exists.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding; its report is gnatcheck.out in the object folder.
  # Delete the old report first, so that no finding of an earlier run is printed.
  gnatcheck_out="$RICEMATH_ADA_OBJ/gnatcheck.out"
  rm -f "$gnatcheck_out"
  gnatcheck_status=0
  gnatcheck -q -P ada/ricemath_conjunction.gpr -rules -from="$PWD/ada/gnatcheck.rules" || gnatcheck_status=$?
  if [ "$gnatcheck_status" -ne 0 ]; then
    # A finding is a line that names a source file, a line and a column, then the rule text.
    findings=""
    if [ -f "$gnatcheck_out" ]; then
      findings=$(grep -E '[.](ads|adb):[0-9]+:[0-9]+' "$gnatcheck_out" || true)
    fi
    if [ -n "$findings" ]; then
      printf 'gnatcheck findings (from %s):\n%s\n' "$gnatcheck_out" "$findings"
    else
      printf 'gnatcheck found no source line in: %s\n' "$gnatcheck_out"
      if [ -f "$gnatcheck_out" ]; then
        printf 'contents of %s:\n' "$gnatcheck_out"
        cat "$gnatcheck_out"
      else
        printf 'the file %s does not exist\n' "$gnatcheck_out"
      fi
    fi
    fail "gnatcheck failed (exit status $gnatcheck_status)"
  fi
else
  require_tool gnatcheck
fi

step "Ada: gnatprove level 2, silver, on the SPARK units"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_conjunction.gpr --level=2 --mode=silver --warnings=error -j2
else
  require_tool gnatprove
fi

step "Ada: AUnit tests for Float and Long_Float (must run; a missing tool fails)"
require_tool gprbuild
require_tool gprls
gprls -P aunit >/dev/null 2>&1 || { missing_tool AUnit; exit 1; }
# A clean build folder: gprbuild does not rebuild when only a compiler switch changes.
rm -rf "$RICEMATH_ADA_OBJ/tests"
gprbuild -q -p -P ada/tests/tests.gpr
# The test program runs from the root of the repository; a failure or crash fails the step.
test_status=0
"$RICEMATH_ADA_OBJ/tests/test_main" "$cargo_version" || test_status=$?
[ "$test_status" -eq 0 ] || fail "Ada AUnit tests failed (exit status $test_status)"

step "Excel XLL: every function with an uncertainty form in the C header has a _U form in excel-xll/"
python3 -I tools/check_xll_uncertain_coverage.py
python3 -I tools/check_xll_uncertain_coverage.py --self-test
python3 -I tools/gen_xll_examples.py --check

step "JavaScript and Excel: every function with an uncertainty form in the C header has one in wasm/ and excel/"
python3 -I tools/check_js_uncertain_coverage.py
python3 -I tools/check_js_uncertain_coverage.py --self-test

step "Fortran and MATLAB: every function with an uncertainty form in the C header has one in fortran/ and matlab/"
python3 -I tools/check_fortran_matlab_uncertain_coverage.py
python3 -I tools/check_fortran_matlab_uncertain_coverage.py --self-test

step "Ada: every function with an uncertainty form in the C header has one in ada/"
python3 -I tools/check_ada_uncertain_coverage.py
python3 -I tools/check_ada_uncertain_coverage.py --self-test

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-conjunction-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_conjunction_wasm.wasm target/wasm/
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs
node --test wasm/tests/number-forms.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_conjunction_wasm.wasm > target/wasm/example.actual
awk '/^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker = 1; next }
     marker && /^```text$/ { block = 1; next }
     block && /^```$/ { exit }
     block { print }' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Python: package name prefix is pyrmath"
# The two halves are split so that this file does not name the old prefix itself.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python

step "Python: pyo3 package build and clippy (python/pyo3, outside the root workspace)"
cargo build --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3
cargo clippy --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --all-targets -- -D warnings
test -f target/pyo3/debug/lib_native_pyo3.so || fail "the pyo3 module target/pyo3/debug/lib_native_pyo3.so was not built"

step "Python: package tests under pytest (ctypes over the C library, and the pyo3 errors)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_CONJUNCTION_LIB="$PWD/target/release/libricemath_conjunction_capi.so" RICEMATH_CONJUNCTION_RESULTS="$PWD/target/python/fixture_results.tsv" RICEMATH_CONJUNCTION_PYO3="$PWD/target/pyo3/debug/lib_native_pyo3.so" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: maturin wheel build (pyo3 module and ctypes layer), install and replay"
require_tool maturin
{
  mkdir -p target/wheels
  find target/wheels -maxdepth 1 -name 'pyrmathconjunction-*.whl' -delete
  bash tools/python/stage_licences.sh
  (cd python && maturin build --quiet --release --locked --offline --out ../target/wheels --target-dir ../target/pyo3-wheel)
  python3 -I tools/python/check_wheel_licences.py target/wheels
  mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathconjunction-*.whl' | sort)
  [ "${#WHEELS[@]}" -eq 1 ] || fail "expected exactly one pyrmathconjunction wheel, found ${#WHEELS[@]}"
  WHEEL="$PWD/${WHEELS[0]}"
  case "$(basename "$WHEEL")" in
    pyrmathconjunction-0.1.2-cp311-abi3-*.whl) ;;
    *) fail "the wheel is not an abi3 (cp311) wheel: $WHEEL" ;;
  esac
  # Inspect the directory directly: an early-closing grep can break the writer under pipefail.
  python3 -I - "$WHEEL" <<'PY'
import sys
from zipfile import ZipFile

with ZipFile(sys.argv[1]) as wheel:
    if "pyrmathconjunction/_native_pyo3.abi3.so" not in wheel.namelist():
        raise SystemExit("the wheel has no pyrmathconjunction/_native_pyo3 module")
PY
  # A fresh virtual environment each run: nothing of an earlier install stays.
  find target/wheel-venv -delete 2>/dev/null || true
  python3 -m venv --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install -q --no-deps --no-index "$WHEEL"
  mkdir -p target/wheel-run
  (
    cd target/wheel-run
    unset RICEMATH_CONJUNCTION_LIB RICEMATH_CONJUNCTION_PYO3 PYTHONPATH
    "$OLDPWD/target/wheel-venv/bin/python" -c 'import pathlib, pyrmathconjunction as rc; assert "wheel-venv" in pathlib.Path(rc.__file__).as_posix(); assert rc._compiled is not None and rc._compiled.__name__ == "pyrmathconjunction._native_pyo3", "the installed wheel does not use the pyo3 module"'
    PYTHONDONTWRITEBYTECODE=1 RICEMATH_CONJUNCTION_RESULTS="$OLDPWD/target/python/fixture_results.tsv" \
      RICEMATH_CONJUNCTION_WHEEL="$WHEEL" \
      "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --rootdir . \
      "$OLDPWD/python/tests/test_replay.py" "$OLDPWD/python/tests/test_pyo3_wheel.py"
  )
}

step "Python: keep.rs is current (tools/gen_keep.py --check)"
python3 -I tools/gen_keep.py --check

step "Python: free-threaded feature set checks with the normal Python (python/pyo3)"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded

step "Python: source package contents, install without a C library, and replay"
{
  find target/sdist -delete 2>/dev/null || true
  (cd python && maturin sdist --out ../target/sdist)
  python3 -I - target/sdist <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"expected one source package, found {len(archives)}")
with tarfile.open(archives[0]) as tar:
    names = [name.split("/", 1)[1] for name in tar.getnames() if "/" in name]
for required in ("Cargo.toml", "Cargo.lock", "src/lib.rs", "capi/Cargo.toml", "capi/src/lib.rs",
                 "python/pyo3/Cargo.toml", "python/pyo3/Cargo.lock", "python/pyo3/src/lib.rs",
                 "python/pyo3/src/keep.rs", "LICENSE-MIT", "LICENSE-APACHE"):
    if required not in names:
        raise SystemExit(f"the source package lacks {required}")
bad = [n for n in names if n.endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    raise SystemExit(f"the source package holds built files: {bad}")
PY
  SDIST_SECONDS=$SECONDS
  bash tools/python/sdist_install_check.sh target/sdist target/python/fixture_results.tsv
  printf 'source package install check: %s seconds\n' "$((SECONDS - SDIST_SECONDS))"
}

mapfile -d '' -t PERL_FILES < <(/usr/bin/find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) -print0 | sort -z)

step "Perl: perl -c and podchecker (perl/)"
for f in "${PERL_FILES[@]}"; do
  perl -Iperl/lib -c "$f"
  if [[ "$f" == *.pm ]]; then
    if ! pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
      printf '%s\n' "$pod_output"; exit 1
    fi
    if printf '%s\n' "$pod_output" | grep -E '\*\*\* (ERROR|WARNING)' ; then exit 1; fi
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# A suppression always names a policy and explains the reason.
perl -ne 'if (/\#\#\s*no\s+critic\b/ && !/\#\# no critic \([A-Za-z][A-Za-z0-9_:]*(?:\s*,\s*[A-Za-z][A-Za-z0-9_:]*)*\) -- \S/) { print "$ARGV:$.: invalid critic exception\n"; $bad = 1 } close ARGV if eof; END { exit($bad ? 1 : 0) }' "${PERL_FILES[@]}"
perlcritic --profile perl/.perlcriticrc "${PERL_FILES[@]}"

step "Perl: perltidy -st shows no change"
for f in "${PERL_FILES[@]}"; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-conjunction-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_CONJUNCTION_LIB="$PWD/target/release/libricemath_conjunction_capi.so" RICEMATH_CONJUNCTION_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Fortran: fpm build and test (fortran/) over the C library"
fortran_fc=gfortran
if ! command -v gfortran >/dev/null 2>&1 && command -v x86_64-conda-linux-gnu-gfortran >/dev/null 2>&1; then
  fortran_fc=x86_64-conda-linux-gnu-gfortran
fi
if [ "$fortran_fc" = gfortran ]; then
  require_tool gfortran
else
  require_tool "$fortran_fc"
fi
require_tool fpm
export FPM_FC="$fortran_fc" FPM_CC="${CC:-gcc}"
cargo build --offline --locked $J --release -p ricemath-conjunction-capi
mkdir -p target/perl target/fortran
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/perl/fixture_results.tsv
fortran_root="$PWD"
# Stage the module so fpm versions without --builddir keep all build output under target.
mkdir -p target/fortran/source
cp -R fortran/. target/fortran/source/
(
  cd target/fortran/source
  export LD_LIBRARY_PATH="$fortran_root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  RICEMATH_UNCERTAIN_REFERENCE="$fortran_root/tests/data/uncertain_reference.tsv" \
  RICEMATH_UNCERTAIN_GEOMETRY="$fortran_root/tests/data/uncertain_geometry.tsv" \
  RICEMATH_CONJUNCTION_RESULTS="$fortran_root/target/perl/fixture_results.tsv" \
    fpm test --link-flag "-L$fortran_root/target/release"
)

step "COBOL: cobc build and test (cobol/) over the C library"
require_tool cobc
cobc_major=$(cobc --version | sed -n '1s/^[^0-9]*\([0-9][0-9]*\)\..*/\1/p')
[ -n "$cobc_major" ] && [ "$cobc_major" -ge 3 ] || fail "required tool cobc must be GnuCOBOL 3 or later"
cargo build --offline --locked $J --release -p ricemath-conjunction-capi
mkdir -p target/perl target/cobol
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/perl/fixture_results.tsv
cobol_root="$PWD"
(
  export LD_LIBRARY_PATH="$cobol_root/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  for src in cobol/test/replay.cob cobol/test/replay32.cob cobol/test/smoke.cob cobol/test/distance3.cob cobol/examples/example.cob cobol/examples/uncertain.cob; do
    name=$(basename "$src" .cob)
    cobc -x -free -static -Wall -I cobol/copy -o "target/cobol/$name" "$src" \
      -L "$cobol_root/target/release" -lricemath_conjunction_capi
    RICEMATH_CONJUNCTION_RESULTS="$cobol_root/target/perl/fixture_results.tsv" "target/cobol/$name"
  done
)

step "R: install the package (r/) and run testthat"
cargo build --offline --locked $J --release -p ricemath-conjunction-capi
rm -rf target/r-lib
mkdir -p target/r-lib
RICEMATH_CONJUNCTION_LIBDIR="$PWD/target/release" RICEMATH_CONJUNCTION_INCLUDE="$PWD/capi/include" \
  R CMD INSTALL --no-docs --library="$PWD/target/r-lib" r
RICEMATH_CONJUNCTION_RESULTS="$PWD/target/perl/fixture_results.tsv" R_LIBS="$PWD/target/r-lib" \
  Rscript -e 'library(testthat); library(ricemathconjunction); res <- test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'
R_LIBS="$PWD/target/r-lib" Rscript r/examples/example.R

step "Perl: standalone CPAN tarball outside the checkout"
python3 - <<'PY_PERL_DIST'
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

root = Path.cwd()
native = next(path for path in sorted((root / "target" / "release").glob("*ricemath_conjunction_capi.*"))
              if path.suffix in {".so", ".dylib", ".dll"})
with tempfile.TemporaryDirectory(prefix="ricemath-cpan-") as staging, \
        tempfile.TemporaryDirectory(prefix="ricemath-cpan-test-") as outside:
    source = Path(staging) / "source"
    shutil.copytree(root / "perl", source)
    for command in (["perl", "Makefile.PL"], ["make", "distcheck"], ["make", "dist"]):
        subprocess.run(command, cwd=source, check=True)
    archive = source / "Math-RiceMath-Conjunction-v0.1.2.tar.gz"
    shutil.unpack_archive(archive, outside)
    unpacked = Path(outside) / "Math-RiceMath-Conjunction-v0.1.2"
    env = {key: value for key, value in os.environ.items()
           if not (key.startswith("RICEMATH_") and key.endswith("_RESULTS"))}
    env["RICEMATH_CONJUNCTION_LIB"] = str(native)
    for command in (["perl", "Makefile.PL"], ["make", "test"]):
        subprocess.run(command, cwd=unpacked, env=env, check=True)
PY_PERL_DIST

step "MATLAB: generated files match the C header"
SECONDS=0
python3 -I tools/matlab/gen_mex.py --check
printf 'MATLAB generation: %s seconds\n' "$SECONDS"
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
SECONDS=0
shopt -s globstar nullglob; MATLAB_FILES=(matlab/**/*.m)
perl -ne 'if ((/mh:ignore_style/ && !/mh:ignore_style -- \S/) || (/pragma\s+Justify/ && !/Justify\(mh_metric, "[^"]+", "[^"\s][^"]*"\);/)) { print "$ARGV:$.: missing justification\n"; $bad = 1 } close ARGV if eof; END { exit($bad ? 1 : 0) }' "${MATLAB_FILES[@]}"
for tool in mh_style mh_lint mh_metric; do
  if "$tool" --help | grep -q -- '--ci'; then "$tool" --ci --single matlab/; else "$tool" --single matlab/; fi
done
printf 'MATLAB miss_hit: %s seconds\n' "$SECONDS"
step "MATLAB: MEX gateway C lint"
SECONDS=0
MATLAB_INC=(-Icapi/include -Imatlab/src -Imatlab/generated -isystem "$(mkoctfile -p OCTINCLUDEDIR)")
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer "${MATLAB_INC[@]}" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 "${MATLAB_INC[@]}"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated -i"$(mkoctfile -p OCTINCLUDEDIR)" matlab/src/mex_core.c
printf 'MATLAB C lint: %s seconds\n' "$SECONDS"
step "MATLAB: mkoctfile --mex build and Octave tests"
SECONDS=0
cargo build --offline --locked $J --release -p ricemath-conjunction-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_conjunction_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_CONJUNCTION_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
printf 'MATLAB build/tests: %s seconds\n' "$SECONDS"

EXCEL_SECONDS=$SECONDS
step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "Absent repository file: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
[ -d "$JS_TOOLS/node_modules/@types/node" ] || { missing_tool @types/node; exit 1; }
tsc --noEmit --strict --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
mapfile -d '' -t EXCEL_FILES < <(find excel -type f \( -name '*.ts' -o -name '*.mjs' -o -name '*.js' \) -print0)
perl -ne 'if (/eslint-disable/ && !m{// eslint-disable-next-line [a-zA-Z0-9_/\@-]+(?:,\s*[a-zA-Z0-9_/\@-]+)* -- \S}) { print "$ARGV:$.: invalid eslint exception\n"; $bad = 1 } close ARGV if eof; END { exit($bad ? 1 : 0) }' "${EXCEL_FILES[@]}"
require_tool eslint
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || { missing_tool typescript-eslint; exit 1; }
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
require_tool prettier
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "Absent repository file: excel/manifest.xml is not present"; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_CONJUNCTION_WASM="$PWD/target/wasm/ricemath_conjunction_wasm.wasm" RICEMATH_CONJUNCTION_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "Absent repository file: excel/tools/addin.mjs is not present"; fi
printf 'Excel steps: %s seconds\n' "$((SECONDS - EXCEL_SECONDS))"

step "C#: build without a package source, format check, tests"
require_tool dotnet
export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet build csharp/tests -o target/csharp/tests --nologo -v q
dotnet format csharp/tests/ConjunctionTests.csproj --verify-no-changes --no-restore
RICEMATH_CONJUNCTION_LIB="$PWD/target/release/libricemath_conjunction_capi.so" dotnet target/csharp/tests/ConjunctionTests.dll

step "C#: pack, check the package, replay the fixtures against the package alone"
bash csharp/pack.sh || fail "csharp/pack.sh failed"

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Icapi/include -Iexcel-xll/src"
XLL_SECONDS=$SECONDS
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-conjunction-capi
printf 'XLL static library: %s seconds\n' "$((SECONDS - XLL_SECONDS))"
XLL_SECONDS=$SECONDS
step "XLL: cross build with -Werror"
mkdir -p target/xll
XLL_LIB="target/$XLL_TARGET/release/libricemath_conjunction_capi.a"
XLL_NATIVE_OUTPUT=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-conjunction-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1)
NATIVE=$(printf '%s\n' "$XLL_NATIVE_OUTPUT" | sed -n 's/.*native-static-libs: //p' | tail -n 1)
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
"$XLL_CC" $XLL_FLAGS -shared -static-libgcc excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_conjunction.xll
"$XLL_CC" $XLL_FLAGS excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
printf 'XLL cross build: %s seconds\n' "$((SECONDS - XLL_SECONDS))"
XLL_SECONDS=$SECONDS
step "XLL: clang-tidy and cppcheck"
XLL_MINGW=$(dirname "$("$XLL_CC" -print-file-name=libkernel32.a)")/../include
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- -std=c11 --target=x86_64-w64-mingw32 -isystem "$XLL_MINGW" -Icapi/include -Iexcel-xll/src
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
printf 'XLL C lint: %s seconds\n' "$((SECONDS - XLL_SECONDS))"
XLL_SECONDS=$SECONDS
step "XLL: UDF harness under wine"
# The harness replays variable-length Monte Carlo draws through its dedicated native-C route.
cargo run --offline --locked $J --quiet -p ricemath-conjunction-wasm --example fixture_results -- --fixed-arity > target/xll/fixture_results.tsv
mkdir -p target/xll/wine
XLL_HOST_CC=gcc
"$XLL_HOST_CC" -shared -fPIC -o target/xll/wine_redir.so excel-xll/tests/wine_redir.c -ldl
LD_PRELOAD="$PWD/target/xll/wine_redir.so" WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_conjunction.xll target/xll/fixture_results.tsv tests/fixtures
printf 'XLL wine harness: %s seconds\n' "$((SECONDS - XLL_SECONDS))"

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

# A step of a task is a file of its own: tools/gate.d/NN-WRITER.sh, in the order of the numbers. It runs in a shell of its own.
for part in tools/gate.d/[0-9][0-9]-*.sh; do
    [ -f "$part" ] || continue
    (. "./$part")
done
printf '\nGATE GREEN\n'
