# Copyright (c) 2026 Kevin J. Rice
"""Make python/pyo3/src/keep.rs from the C headers, or check that the file is current.

The module file of the Python package must export every C function, so that the ctypes layer can
load the module file when no separate C library exists. The list is made from the headers; the gate
runs this tool with --check, so that a new C function cannot be forgotten.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADERS = (
    ROOT / "capi" / "include" / "ricemath_conjunction.h",
    ROOT / "capi" / "include" / "ricemath_conjunction_uncertain.h",
    ROOT / "capi" / "include" / "ricemath_conjunction_numbers.h",
)
OUT = ROOT / "python" / "pyo3" / "src" / "keep.rs"
DECLARATION = re.compile(r"^[A-Za-z_][\w \t]*?[ \t*]+(rm_conjunction_\w+)\(", re.MULTILINE)


def names() -> list[str]:
    """Return the exported function names of the headers, sorted, with no repeat."""
    found = set()
    for header in HEADERS:
        found.update(DECLARATION.findall(header.read_text(encoding="utf-8")))
    return sorted(found)


def render(functions: list[str]) -> str:
    """Return the text of keep.rs."""
    lines = [
        "// Copyright (c) 2026 Kevin J. Rice",
        "// Made by tools/gen_keep.py from the C headers. Do not edit by hand.",
        "//! Keeps every exported C function in the module file, for the ctypes layer.",
        "",
        "use core::sync::atomic::AtomicPtr;",
        "",
        "/// One pointer to each exported C function; the linker keeps the exports because of it.",
        "#[used]",
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [",
    ]
    for name in functions:
        expression = f"ricemath_conjunction_capi::{name} as *mut ()"
        line = f"    AtomicPtr::new({expression}),"
        lines += (
            [line]
            if len(line) <= 100
            else ["    AtomicPtr::new(", f"        {expression},", "    ),"]
        )
    lines += ["];", ""]
    return "\n".join(lines)


def main(argv: list[str]) -> int:
    """Write keep.rs, or with --check compare it."""
    text = render(names())
    if "--check" in argv:
        if not OUT.is_file() or OUT.read_text(encoding="utf-8") != text:
            name = OUT.relative_to(ROOT)
            print(f"{name} is not current: run python3 tools/gen_keep.py", file=sys.stderr)
            return 1
        return 0
    OUT.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
