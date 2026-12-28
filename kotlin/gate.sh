#!/usr/bin/env bash
# Gate of the Kotlin package: generator check, build, four tests and the example of the page.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: required tool $tool is absent" >&2; exit 1; }
done
kotlinc_real=$(readlink -f "$(command -v kotlinc)")
stdlib="$(dirname "$kotlinc_real")/../lib/kotlin-stdlib.jar"
[ -f "$stdlib" ] || { echo "Kotlin: kotlin-stdlib.jar is not in the lib folder beside kotlinc" >&2; exit 1; }

echo "Kotlin: generator check"
python3 -I tools/gen_kotlin.py --check

echo "Kotlin: C library"
cargo build --release --offline --locked -p ricemath-conjunction-capi
lib="$PWD/target/release/libricemath_conjunction_capi.so"
[ -f "$lib" ] || { echo "Kotlin: $lib was not built" >&2; exit 1; }

echo "Kotlin: build"
rm -rf target/kotlin
mkdir -p target/kotlin/java target/kotlin/main target/kotlin/example
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/conjunction/*.java
kotlinc -Werror -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main \
  kotlin/src/main/kotlin/com/ricemath/conjunction/kotlin/*.kt kotlin/src/test/kotlin/*.kt

run_java() {
  java --enable-native-access=ALL-UNNAMED -Dricemath.conjunction.lib="$lib" "$@"
}
cp_main="target/kotlin/java:target/kotlin/main:$stdlib"
for name in coverage replay errors page; do
  echo "Kotlin: test $name"
  run_java -cp "$cp_main" com.ricemath.conjunction.kotlin.TestMainKt "$name"
done

echo "Kotlin: example of the page"
python3 -I - <<'PY'
import re
from pathlib import Path

text = Path("kotlin/README.md").read_text()
quick = text.split("## Quick start", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", quick, re.DOTALL)
out = re.search(r"Output:\n\n```text\n(.*?)```", quick, re.DOTALL)
if not code or not out:
    raise SystemExit("Kotlin: the page has no example or no output block")
Path("target/kotlin/example/Example.kt").write_text(code.group(1))
Path("target/kotlin/example/expected.txt").write_text(out.group(1))
PY
kotlinc -Werror -jvm-target 22 -cp "$cp_main" -d target/kotlin/example/classes target/kotlin/example/Example.kt
run_java -cp "$cp_main:target/kotlin/example/classes" ExampleKt > target/kotlin/example/actual.txt
diff -u target/kotlin/example/expected.txt target/kotlin/example/actual.txt
echo "Kotlin: gate passed"
