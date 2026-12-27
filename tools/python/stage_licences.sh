#!/usr/bin/env bash
# Copyright (c) 2026 Kevin J. Rice
# Copy the licence files of the root into python/ before maturin builds a wheel.
# Usage: tools/python/stage_licences.sh   (the root is found from this script's place)
# Stops when one of the three files is missing in the root: maturin would otherwise build a wheel without it.
set -euo pipefail

ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
for name in LICENSE-MIT LICENSE-APACHE NOTICE; do
  [ -f "$ROOT/$name" ] || { echo "missing licence file in the root: $name" >&2; exit 1; }
done
cp "$ROOT/LICENSE-MIT" "$ROOT/LICENSE-APACHE" "$ROOT/NOTICE" "$ROOT/python/"
echo "staged LICENSE-MIT, LICENSE-APACHE and NOTICE into python/"
