"""Gate check of the fixtures (standard library only): python3 -I tools/check_fixtures.py.

tests/fixtures/MANIFEST lists the sha256 of each fixture file and of the generator sources
(tools/oracle/formulas.py, tools/oracle/gen_fixtures.py), and the number of data rows of each
fixture file. A hand edit of a fixture, or a change of a generator source without a new run of
the generator, changes a sha256 and fails this check. Every file in tests/fixtures/ must be
listed, and each fixture file must start with the generator header line.
"""

from __future__ import annotations

import hashlib
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FIX = ROOT / "tests" / "fixtures"
NEEDED = ["tools/oracle/formulas.py", "tools/oracle/gen_fixtures.py"]
HEADER = "# generator: tools/oracle/gen_fixtures.py "


def check_file(rel: str, digest: str, rows: str) -> list[str]:
    """Return the faults of one MANIFEST line."""
    path = ROOT / rel
    if not path.is_file():
        return [f"{rel}: listed in MANIFEST but missing"]
    data = path.read_bytes()
    errors = []
    if hashlib.sha256(data).hexdigest() != digest:
        errors.append(f"{rel}: sha256 differs from MANIFEST (hand edit, or generator not run)")
    if path.parent == FIX:
        text = data.decode("utf-8").splitlines()
        if not text or not text[0].startswith(HEADER):
            errors.append(f"{rel}: first line is not the generator header")
        body = [t for t in text if not t.startswith("#")]
        if len(body) - 1 != int(rows):
            errors.append(f"{rel}: {len(body) - 1} data rows, MANIFEST says {rows}")
    return errors


def main() -> int:
    """Check the MANIFEST; print the faults or one line of success."""
    errors: list[str] = []
    listed: set[pathlib.Path] = set()
    for line in (FIX / "MANIFEST").read_text(encoding="utf-8").splitlines():
        if line.startswith("#") or not line.strip():
            continue
        digest, rows, rel = line.split(None, 2)
        listed.add(ROOT / rel)
        errors += check_file(rel, digest, rows)
    errors += [
        f"{path.relative_to(ROOT)}: not listed in tests/fixtures/MANIFEST"
        for path in sorted(FIX.iterdir())
        if path.name != "MANIFEST" and path not in listed
    ]
    errors += [
        f"{rel}: must be listed in tests/fixtures/MANIFEST"
        for rel in NEEDED
        if ROOT / rel not in listed
    ]
    for e in errors:
        print(f"check_fixtures: {e}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_fixtures: {len(listed)} files match tests/fixtures/MANIFEST")
    return 0


if __name__ == "__main__":
    sys.exit(main())
