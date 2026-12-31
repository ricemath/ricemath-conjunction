#!/usr/bin/env bash
# Gate of the PHP package: generated files are current, the C library is built, and each test runs.
set -euo pipefail
command -v php >/dev/null 2>&1 || { echo "MISSING TOOL: php" >&2; exit 1; }

cd "$(dirname "$0")/.."
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "MISSING TOOL: $tool" >&2; exit 1; }
done

php -r 'if (version_compare(PHP_VERSION, "8.2.0", "<")) { fwrite(STDERR, "PHP " . PHP_VERSION . " is older than 8.2\n"); exit(1); }'
php -r 'if (!extension_loaded("ffi")) { fwrite(STDERR, "MISSING TOOL: PHP ffi\n"); exit(1); }'

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-conjunction-capi
lib="$PWD/target/release/libricemath_conjunction_capi.so"
test -f "$lib"
mkdir -p target/php

# The replay data is in the repository (tests/data and tests/fixtures), the same files that the
# Java step reads. No step of this gate writes it, so no file of an earlier step is used.

while IFS= read -r -d '' file; do
  php -l "$file" >/dev/null
done < <(find php -name '*.php' -print0)

export RICEMATH_CONJUNCTION_LIB="$lib"
for test in coverage replay errors loader page; do
  echo "== php/tests/$test.php"
  php -d ffi.enable=1 -d error_reporting=-1 "php/tests/$test.php"
done
echo "PHP package tests: ok"
