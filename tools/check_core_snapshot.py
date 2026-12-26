"""Check the vendored copy of the shared number crate against its SNAPSHOT file.

Usage: python3 -I tools/check_core_snapshot.py [folder] | --self-test

Each `file <sha256> <path>` line of SNAPSHOT must match one regular file of the folder. A missing,
extra, changed or linked file fails and the message names the file. Standard library only.
"""

import hashlib
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor/generated/num-core"


def listed(folder: Path) -> tuple[dict[str, str], list[str]]:
    """Read the `file` lines of SNAPSHOT: path to digest, and the errors."""
    errors = []
    table = {}
    snapshot = folder / "SNAPSHOT"
    if not snapshot.is_file() or snapshot.is_symlink():
        return table, [f"{snapshot}: SNAPSHOT is missing"]
    for line in snapshot.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ", 2)
        if parts[0] != "file":
            continue
        if len(parts) != 3 or len(parts[1]) != 64:
            errors.append(f"SNAPSHOT: bad line: {line}")
            continue
        table[parts[2]] = parts[1]
    return table, errors


def check(folder: Path) -> list[str]:
    """Return the errors of one folder."""
    table, errors = listed(folder)
    for rel, digest in sorted(table.items()):
        path = folder / rel
        if path.is_symlink():
            errors.append(f"{rel}: is a link")
        elif not path.is_file():
            errors.append(f"{rel}: listed in SNAPSHOT but missing")
        elif hashlib.sha256(path.read_bytes()).hexdigest() != digest:
            errors.append(f"{rel}: changed (sha256 differs from SNAPSHOT)")
    if not table:
        return errors
    for path in sorted(folder.rglob("*")):
        rel = path.relative_to(folder).as_posix()
        if path.is_symlink():
            if rel not in table:
                errors.append(f"{rel}: is a link")
        elif path.is_file() and rel != "SNAPSHOT" and rel not in table:
            errors.append(f"{rel}: extra file, not in SNAPSHOT")
    return errors


def self_test() -> int:
    """Break a copy in four ways; each must fail and name the file."""
    work = ROOT / "target/check_core_snapshot_selftest"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    failed = []
    cases = ["change", "missing", "extra", "link"]
    for case in cases:
        copy = work / case
        shutil.copytree(DEFAULT, copy)
        if check(copy):
            failed.append(f"{case}: a clean copy was refused")
        target = copy / "src/lib.rs"
        if case == "change":
            target.write_bytes(target.read_bytes() + b" ")
            name = "src/lib.rs"
        elif case == "missing":
            target.unlink()
            name = "src/lib.rs"
        elif case == "extra":
            (copy / "src/extra.rs").write_bytes(b"")
            name = "src/extra.rs"
        else:
            target.unlink()
            target.symlink_to(copy / "src/rules.rs")
            name = "src/lib.rs"
        errors = check(copy)
        if not any(name in e for e in errors):
            failed.append(f"{case}: not refused or file not named: {errors}")
    shutil.rmtree(work)
    for line in failed:
        print(f"check_core_snapshot self-test: {line}", file=sys.stderr)
    if not failed:
        print("check_core_snapshot self-test: ok")
    return 1 if failed else 0


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    folder = Path(argv[0]) if argv else DEFAULT
    errors = check(folder)
    for line in errors:
        print(f"check_core_snapshot: {line}", file=sys.stderr)
    if not errors:
        print(f"check_core_snapshot: {folder} matches SNAPSHOT")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
