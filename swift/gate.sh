#!/usr/bin/env bash
# Gate of the Swift package: generator check, C library, build, tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Swift: required tool $tool is absent" >&2; exit 1; }
done

echo "Swift: generator check"
python3 -I tools/gen_swift.py --check

echo "Swift: C library"
cargo build --release --offline --locked -p ricemath-conjunction-capi
release="$PWD/target/release"
[ -f "$release/libricemath_conjunction_capi.so" ] || { echo "Swift: the C library was not built" >&2; exit 1; }

# The replay data is in tests/fixtures and tests/data: no step of the gate writes it.
for data in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv tests/data/monte_carlo.tsv \
  tests/data/distance3.tsv tests/data/uncertain_reference.tsv; do
  [ -s "$data" ] || { echo "Swift: the replay data $data is absent" >&2; exit 1; }
done

scratch="$PWD/target/swift"
mkdir -p "$scratch"
link=(-Xlinker -L"$release" -Xlinker -rpath -Xlinker "$release")

echo "Swift: tests"
swift test --package-path swift --scratch-path "$scratch" -Xswiftc -warnings-as-errors "${link[@]}" \
  2>&1 | tee "$scratch/test.log"
executed=$(sed -n 's/.*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures.*/\1/p' "$scratch/test.log" | tail -1)
if [ -z "$executed" ] || [ "$executed" -lt 1 ]; then echo "Swift: no test was executed" >&2; exit 1; fi
if grep -q 'skipped' "$scratch/test.log"; then echo "Swift: a test was skipped" >&2; exit 1; fi
echo "Swift: $executed tests executed"

echo "Swift: example of the page"
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path("swift/README.md").read_text()
quick = text.split("## Quick start", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", quick, re.DOTALL)
out = re.search(r"Output:\n\n```text\n(.*?)```", quick, re.DOTALL)
if not code or not out:
    raise SystemExit("Swift: the page has no example or no output block")
if code.group(1) != Path("swift/Sources/RiceMathConjunctionExample/main.swift").read_text():
    raise SystemExit("Swift: the example of the page differs from the example program")
Path("target/swift/expected.txt").write_text(out.group(1))
PY
swift build --package-path swift --scratch-path "$scratch" -Xswiftc -warnings-as-errors "${link[@]}" \
  --product RiceMathConjunctionExample
"$scratch/debug/RiceMathConjunctionExample" > "$scratch/actual.txt"
diff -u "$scratch/expected.txt" "$scratch/actual.txt"
echo "Swift: gate passed"
