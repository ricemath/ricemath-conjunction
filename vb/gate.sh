#!/usr/bin/env bash
# Gate of the Visual Basic package: build with no package source, run the tests, run the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Visual Basic: required tool $tool is absent" >&2; exit 1; }
done
export DOTNET_NOLOGO=1 DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1

echo "Visual Basic: C library"
cargo build --release --offline --locked -p ricemath-conjunction-capi
lib="$PWD/target/release/libricemath_conjunction_capi.so"
[ -f "$lib" ] || { echo "Visual Basic: $lib was not built" >&2; exit 1; }

# The replay data are the committed tables that the C# tests read: tests/fixtures/values.tsv,
# tests/fixtures/values_f32.tsv and tests/data/uncertain_reference.tsv. No command writes them.
for table in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv tests/data/uncertain_reference.tsv; do
  [ -f "$table" ] || { echo "Visual Basic: replay data $table is absent" >&2; exit 1; }
done

echo "Visual Basic: example of the page"
mkdir -p target/vb/example target/vb/nosrc
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path("vb/README.md").read_text()
quick = text.split("## Quick start", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", quick, re.DOTALL)
out = re.search(r"Output:\n\n```text\n(.*?)```", quick, re.DOTALL)
if not code or not out:
    raise SystemExit("Visual Basic: the page has no example or no output block")
Path("target/vb/example/Program.vb").write_text(code.group(1))
Path("target/vb/example/expected.txt").write_text(out.group(1))
PY
# The example project compiles the file that the page produced.
cp target/vb/example/Program.vb vb/example/Program.vb

echo "Visual Basic: build"
for project in vb/example/Example.vbproj vb/tests/RiceMath.Conjunction.Vb.Tests.vbproj; do
  dotnet build "$project" -c Release -warnaserror --nologo -v q -p:RestoreSources="$PWD/target/vb/nosrc"
done

echo "Visual Basic: tests"
RICEMATH_CONJUNCTION_LIB="$lib" dotnet target/vb/bin/RiceMath.Conjunction.Vb.Tests/Release/net10.0/RiceMath.Conjunction.Vb.Tests.dll

echo "Visual Basic: example of the page, run"
RICEMATH_CONJUNCTION_LIB="$lib" dotnet target/vb/bin/Example/Release/net10.0/Example.dll > target/vb/example/actual.txt
diff -u target/vb/example/expected.txt target/vb/example/actual.txt
echo "Visual Basic: gate passed"
