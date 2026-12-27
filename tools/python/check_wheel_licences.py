#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check that each .whl in a folder carries the licence files of the root.

Usage: python3 -I tools/python/check_wheel_licences.py FOLDER

For each .whl in FOLDER, the *.dist-info/licenses/ folder must hold LICENSE-MIT, LICENSE-APACHE and NOTICE,
each equal to the root file. Line ends are made the same (CRLF to LF) before the comparison, because
Windows can change them. Exits 1 with a message on the first problem; exits 1 when FOLDER has no wheel.
"""

import pathlib
import sys
import zipfile

LICENCE_FILES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normal(data: bytes) -> bytes:
    return data.replace(b"\r\n", b"\n")


def root_files(root: pathlib.Path) -> dict[str, bytes]:
    return {name: normal((root / name).read_bytes()) for name in LICENCE_FILES}


def wheel_problems(wheel: pathlib.Path, wanted: dict[str, bytes]) -> list[str]:
    problems = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name, text in wanted.items():
            matches = [
                entry
                for entry in names
                if (parts := entry.split("/")) is not None
                and len(parts) == 3
                and parts[0].endswith(".dist-info")
                and parts[1] == "licenses"
                and parts[2] == name
            ]
            if not matches:
                problems.append(f"{wheel.name}: no .dist-info/licenses/{name}")
                continue
            for entry in matches:
                if normal(archive.read(entry)) != text:
                    problems.append(f"{wheel.name}: {entry} differs from the root {name}")
    return problems


def main(argv: list[str]) -> int:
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
    problems = []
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
