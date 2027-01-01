"""Check that each in-scope function of docs/uncertainty-scope.md has a C form (standard library).

Reads the table of docs/uncertainty-scope.md and the C header
capi/include/ricemath_conjunction_uncertain.h. Each function marked `in scope` must have a `_u` or a
`_propagate` form in the header, in f64 and in f32. Only the table rows before the first row of
`## Seams` count. A function that the page cannot give a C form lists its reason in EXEMPT.
Usage: check_scope_header.py [--header PATH] [--self-test]
"""
import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SCOPE = ROOT / "docs/uncertainty-scope.md"
HEADER = ROOT / "capi/include/ricemath_conjunction_uncertain.h"

# Function name -> reason why it has no C uncertainty form.
EXEMPT: dict[str, str] = {
    "mahalanobis_3d_tail": (
        "Rust-only uncertainty form in src/uncertain.rs; "
        "C and language bindings are outside its scope"
    ),
}

ROW = re.compile(r"^\| `([a-z0-9_]+)` \| in scope \|", re.MULTILINE)


def in_scope(text: str) -> list[str]:
    """Return the functions that the scope page marks as in scope."""
    return ROW.findall(text.split("## Seams", 1)[0])


def declared(text: str) -> set[str]:
    """Return the names `rm_conjunction_<name>_u|_propagate` (and `_f32` forms) of a header text."""
    pattern = r"\brm_conjunction_([a-z0-9_]+?)(_f32)?_(u|propagate)(_f32)?\s*\("
    found = set()
    for m in re.finditer(pattern, text):
        f32 = bool(m.group(2) or m.group(4))
        found.add((m.group(1), m.group(3), f32))
    return found


def problems(functions: list[str], header: str) -> list[str]:
    """Return one message per in-scope function that lacks a C form in f64 or f32."""
    forms = declared(header)
    out = []
    for name in functions:
        if name in EXEMPT:
            continue
        for kind in ("u", "propagate"):
            have64 = (name, kind, False) in forms
            have32 = (name, kind, True) in forms
            if have64 or have32:
                if not (have64 and have32):
                    lacking = "f32" if have64 else "f64"
                    out.append(f"{name}: the {kind} form is missing in {lacking}")
                break
        else:
            out.append(f"{name}: in scope, but no _u or _propagate form in the C header")
    return out


def self_test(functions: list[str], header: str) -> int:
    """Remove one form from a copy of the header text; the check must fail and name it."""
    victim = functions[0]
    lines = [
        ln
        for ln in header.splitlines()
        if not re.search(rf"\brm_conjunction_{victim}(_f32)?_(u|propagate)(_f32)?\s*\(", ln)
    ]
    found = problems(functions, "\n".join(lines))
    if not any(victim in msg for msg in found):
        print(f"scope check self-test: removing {victim} did not fail the check", file=sys.stderr)
        return 1
    print(f"scope check self-test: ok (removed {victim})")
    return 0


def main() -> int:
    """Run the check or the self-test and return the exit code."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--header", type=pathlib.Path, default=HEADER)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    functions = in_scope(SCOPE.read_text(encoding="utf-8"))
    if len(functions) < 20:
        print(f"scope check: only {len(functions)} in-scope functions found", file=sys.stderr)
        return 1
    header = args.header.read_text(encoding="utf-8")
    if args.self_test:
        return self_test(functions, header)
    found = problems(functions, header)
    for msg in found:
        print(f"scope check: {msg}", file=sys.stderr)
    if not found:
        exempt = [name for name in functions if name in EXEMPT]
        for name in exempt:
            print(f"scope check: exempt {name}: {EXEMPT[name]}")
        covered = len(functions) - len(exempt)
        print(f"scope check: ok ({covered} in-scope functions have a C form; {len(exempt)} exempt)")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
