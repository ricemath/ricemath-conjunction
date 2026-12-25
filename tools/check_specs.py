"""Gate check of spec/*.yaml (standard library only): python3 -I tools/check_specs.py.

Each spec names a function module declared in src/lib.rs, has the keys below, a `read:` value
for each citation, the routes O, X and P with a test file, and a fixture `<file> <key>` whose
key has rows in that file; each function of the spec has rows in that file. Each `pub fn` of a
function module is in the `functions` list of exactly one spec of that module, and each function
of the fixture file is in a spec. A spec has status `implemented` exactly when all its functions
exist (a part is an error), and then its test file exists.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "approach",
    "gauss2",
    "normal",
    "encounter",
    "foster",
    "chan",
    "alfano",
    "square",
    "screen",
    "monte_carlo",
    "distance3",
]
KEYS = [
    "name",
    "module",
    "status",
    "row",
    "functions",
    "signatures",
    "summary",
    "fixture",
    "formula",
    "range_note",
    "citations",
    "validation",
    "types",
]
READ = {"direct", "via", "none"}


def keys_of(fixture_file: str) -> set[str] | None:
    """Return the function names of a fixture file, or None when it is missing."""
    path = ROOT / "tests" / "fixtures" / fixture_file
    if not path.is_file():
        return None
    return {
        line.split("\t", 1)[0]
        for line in path.read_text(encoding="utf-8").splitlines()
        if not line.startswith("#")
    }


def module_functions(errors: list[str]) -> dict[str, str]:
    """Return the map `pub fn` name -> module, for the function modules."""
    lib = (ROOT / "src" / "lib.rs").read_text(encoding="utf-8")
    fns: dict[str, str] = {}
    for mod in MODULES:
        path = ROOT / "src" / f"{mod}.rs"
        if not path.is_file() or f"pub mod {mod};" not in lib:
            errors.append(f"module {mod}: src/{mod}.rs missing or not declared in src/lib.rs")
            continue
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE):
            fns[name] = mod
    return fns


def check_spec(
    spec: pathlib.Path,
    fns: dict[str, str],
    owner: dict[str, pathlib.Path],
    fixture_functions: set[str],
) -> list[str]:
    """Return the faults of one spec file."""
    text = spec.read_text(encoding="utf-8")
    top = dict(re.findall(r"^(\w+):\s*(.*)$", text, re.MULTILINE))
    where = spec.relative_to(ROOT)
    missing = [k for k in KEYS if k not in top]
    if missing:
        return [f"{where}: missing keys {missing}"]
    errors = []
    name, mod, status = top["name"], top["module"], top["status"]
    if spec.stem != name:
        errors.append(f"{where}: file name differs from name {name}")
    if mod not in MODULES:
        errors.append(f"{where}: module {mod} is not a function module")
    listed = [f.strip() for f in top["functions"].strip("[]").split(",") if f.strip()]
    if not listed:
        errors.append(f"{where}: functions list is empty")
    for f in listed:
        if f in owner:
            errors.append(f"{where}: {f} is also in {owner[f]}")
        owner[f] = where
        if f"pub fn {f}<" not in text:
            errors.append(f"{where}: signatures do not name pub fn {f}")
    errors += check_fixture(where, top["fixture"].split(), listed, fixture_functions)
    errors += check_citations_and_routes(where, text)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    exist = [fns.get(f) == mod for f in listed]
    return errors + check_status(where, status, exist, tests)


def check_status(
    where: pathlib.Path,
    status: str,
    exist: list[bool],
    tests: list[str],
) -> list[str]:
    """Return the faults of the status of one spec."""
    if status not in ("planned", "implemented"):
        return [f"{where}: status must be planned or implemented"]
    if any(exist) and not all(exist):
        return [f"{where}: only some of its functions exist"]
    if all(exist) != (status == "implemented"):
        return [f"{where}: status {status}, but the functions exist: {all(exist)}"]
    if status == "implemented":
        return [f"{where}: test file {t} missing" for t in set(tests) if not (ROOT / t).is_file()]
    return []


def check_citations_and_routes(where: pathlib.Path, text: str) -> list[str]:
    """Return the faults of the citations and the routes of one spec."""
    errors = []
    reads = re.findall(r"^\s+read:\s*(\S+)", text, re.MULTILINE)
    if not reads or any(r not in READ for r in reads):
        errors.append(f"{where}: each citation needs read: direct, via or none")
    vias = len(re.findall(r"^\s+via:", text, re.MULTILINE))
    if len(re.findall(r"^\s+read:\s*via\b", text, re.MULTILINE)) != vias:
        errors.append(f"{where}: each citation with read: via needs a via: line")
    routes = re.findall(r"^\s+- route:\s*(\S+)", text, re.MULTILINE)
    tests = re.findall(r"^\s+test:\s*(\S+)", text, re.MULTILINE)
    if sorted(routes) != ["O", "P", "X"] or len(tests) != 3:
        errors.append(f"{where}: needs the routes O, X and P, each with a test")
    return errors


def check_fixture(
    where: pathlib.Path, parts: list[str], listed: list[str], fixture_functions: set[str]
) -> list[str]:
    """Return the faults of the fixture key of one spec."""
    if len(parts) != 2:
        return [f"{where}: fixture must be '<file> <key>'"]
    ks = keys_of(parts[0])
    if ks is None:
        return [f"{where}: fixture file {parts[0]} missing"]
    if parts[1] not in ks:
        return [f"{where}: fixture key {parts[1]} has no rows in {parts[0]}"]
    fixture_functions.update(ks)
    return [f"{where}: {f} has no rows in {parts[0]}" for f in listed if f not in ks]


def main() -> int:
    """Check every spec; print the faults or one line of success."""
    errors: list[str] = []
    fns = module_functions(errors)
    owner: dict[str, pathlib.Path] = {}
    fixture_functions: set[str] = set()
    specs = sorted((ROOT / "spec").glob("*.yaml"))
    for spec in specs:
        errors += check_spec(spec, fns, owner, fixture_functions)
    errors += [
        f"src/{mod}.rs: pub fn {n} is in no spec" for n, mod in fns.items() if n not in owner
    ]
    errors += [
        f"tests/fixtures: function {n} is in no spec"
        for n in sorted(fixture_functions - {"function"})
        if n not in owner
    ]
    for e in errors:
        print(f"check_specs: {e}", file=sys.stderr)
    if errors:
        return 1
    print(
        f"check_specs: {len(specs)} specs, {len(owner)} functions, {len(fns)} implemented, "
        "all consistent"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
