#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Install the Python source package in a new virtual environment with no built C library, then replay.
# Usage: tools/python/sdist_install_check.sh <folder with the .tar.gz> <results file>
set -euo pipefail

if [ "$#" -ne 2 ]; then echo "usage: $0 <folder with the .tar.gz> <results file>" >&2; exit 2; fi
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
SDIST_DIR=$(cd "$1" && pwd)
RESULTS=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
shopt -s nullglob
archives=("$SDIST_DIR"/*.tar.gz)
[ "${#archives[@]}" -eq 1 ] || { echo "expected one .tar.gz in $SDIST_DIR, found ${#archives[@]}" >&2; exit 1; }
ARCHIVE=${archives[0]}

WORK=$(mktemp -d "${TMPDIR:-/tmp}/sdist-check.XXXXXX")
trap 'rm -rf "$WORK"' EXIT
unset RICEMATH_CONJUNCTION_LIB PYTHONPATH RICEMATH_CONJUNCTION_PYO3
export PYTHONDONTWRITEBYTECODE=1

python3 -m venv --system-site-packages "$WORK/venv"
if [ -x "$WORK/venv/bin/python" ]; then PY="$WORK/venv/bin/python"; else PY="$WORK/venv/Scripts/python.exe"; fi

if "$PY" -c 'import maturin' 2>/dev/null; then
  "$PY" -m pip install --no-deps --no-build-isolation "$ARCHIVE"
else
  # maturin is only a program here: unpack, build the wheel offline and install it.
  mkdir "$WORK/unpacked"
  tar -xzf "$ARCHIVE" -C "$WORK/unpacked"
  src=("$WORK"/unpacked/*/)
  (cd "${src[0]}" && maturin build --release --offline --out "$WORK/wheel")
  "$PY" -m pip install --no-deps --no-index --find-links "$WORK/wheel" pyrmathconjunction
fi

SITE=$("$PY" -c 'import sysconfig; print(sysconfig.get_paths()["purelib"])')
if [ -e "$SITE/pyrmathconjunction/_lib" ]; then echo "the install holds _lib/: $SITE/pyrmathconjunction/_lib" >&2; exit 1; fi

mkdir "$WORK/run"
cd "$WORK/run"
"$PY" - <<'PY'
import pyrmathconjunction
from pyrmathconjunction import _native

lib = _native.load()
module = _native._module_path()
assert module is not None, "the pyo3 module file was not found"
assert lib._name == str(module), f"the ctypes layer loaded {lib._name}, not {module}"
assert pyrmathconjunction._compiled is not None
PY
RICEMATH_CONJUNCTION_RESULTS="$RESULTS" "$PY" -m pytest -q -p no:cacheprovider --rootdir . "$ROOT/python/tests/test_replay.py"
