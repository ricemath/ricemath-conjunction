# Copyright (c) 2026 Kevin J. Rice
"""Check that each .whl in a folder carries the licence files of the root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

For each .whl in FOLDER, the *.dist-info/licenses/ folder must hold LICENSE-MIT,
LICENSE-APACHE and NOTICE, each equal to the root file. Line ends are made the same
(CRLF to LF) before the comparison, because Windows can change them.
Exits 1 with a message on each problem, and 1 when FOLDER has no wheel.
"""

import pathlib
import sys
import zipfile

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    """Return the bytes with CRLF line ends made LF."""
    return data.replace(b"\r\n", b"\n")


def root_files(root: pathlib.Path) -> dict[str, bytes]:
    """Return the normalised text of each licence file of the root."""
    return {name: normal((root / name).read_bytes()) for name in LICENCE_FILES}


def licence_entries(names: list[str], name: str) -> list[str]:
    """Return the archive entries that are <dist>.dist-info/licenses/<name>."""
    return [entry for entry in names if is_licence_entry(entry, name)]


def is_licence_entry(entry: str, name: str) -> bool:
    """Return True when the archive entry is <dist>.dist-info/licenses/<name>."""
    parts = entry.split("/")
    return (
        len(parts) == 3
        and parts[0].endswith(".dist-info")
        and parts[1] == "licenses"
        and parts[2] == name
    )


def wheel_problems(wheel: pathlib.Path, wanted: dict[str, bytes]) -> list[str]:
    """Return the problems of one wheel, as messages."""
    problems: list[str] = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name, text in wanted.items():
            entries = licence_entries(names, name)
            if not entries:
                problems.append(f"{wheel.name}: no .dist-info/licenses/{name}")
            problems.extend(
                f"{wheel.name}: {entry} differs from the root {name}"
                for entry in entries
                if normal(archive.read(entry)) != text
            )
    return problems


def main(argv: list[str]) -> int:
    """Check every wheel of the folder named in argv and return the exit status."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    folder = pathlib.Path(argv[1])
    root = pathlib.Path(__file__).resolve().parents[2]
    wanted = root_files(root)
    wheels = sorted(folder.glob("*.whl"))
    if not wheels:
        print(f"no .whl in {folder}", file=sys.stderr)
        return 1
    problems: list[str] = []
    for wheel in wheels:
        problems.extend(wheel_problems(wheel, wanted))
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        return 1
    print(f"{len(wheels)} wheel(s) in {folder} carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
