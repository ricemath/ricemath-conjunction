"""Coverage of the uncertainty forms in wasm/ (JavaScript) and excel/ (standard library only).

Reads the C header capi/include/ricemath_conjunction_uncertain.h and lists each function that has a
`_u` or `_propagate` form. Each must have a member in the UNCERTAIN table of wasm/js/conjunction.js
and an exported `<name>_u` function in excel/src/uncertain_functions.ts, or be in EXEMPT with a reason.
Run `--self-test` to prove that the check fails when one form is removed.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_conjunction_uncertain.h"
WASM = ROOT / "wasm/js/conjunction.js"
EXCEL = ROOT / "excel/src/uncertain_functions.ts"

# C name -> reason why the language cannot offer the form.
EXEMPT_WASM: dict[str, str] = {}
EXEMPT_EXCEL: dict[str, str] = {}


def c_functions(text: str) -> set[str]:
    """Return the base names that have a `_u` or `_propagate` form in the header text."""
    pattern = r"\brm_conjunction_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\s*\("
    return {m.group(1) for m in re.finditer(pattern, text)}


def camel(name: str) -> str:
    """Return the JavaScript member name of a C name (`mahalanobis_2d` gives `mahalanobis2d`)."""
    head, *rest = name.replace("_2d", "2d").split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def problems(c_names: set[str], wasm_text: str, excel_text: str) -> list[str]:
    """Return one message for each coverage fault."""
    table = wasm_text[wasm_text.index("const UNCERTAIN = {") :].split("};", 1)[0]
    out = []
    for name in sorted(c_names):
        if name not in EXEMPT_WASM and not re.search(rf"\b{camel(name)}:", table):
            out.append(f"{name}: has an uncertainty form in C and none in wasm/")
        if name not in EXEMPT_EXCEL and f"export function {name}_u(" not in excel_text:
            out.append(f"{name}: has an uncertainty form in C and none in excel/")
    return out


def main() -> int:
    """Run the check or the self-test and return the exit code."""
    c_names = c_functions(HEADER.read_text())
    wasm_text, excel_text = WASM.read_text(), EXCEL.read_text()
    found = problems(c_names, wasm_text, excel_text)
    if "--self-test" in sys.argv:
        broken_w = wasm_text.replace("missVectorRtn: 3,", "")
        broken_e = excel_text.replace("export function closest_approach_u(", "export function x(")
        names = {p.split(":")[0] for p in problems(c_names, broken_w, broken_e)}
        if names != {"miss_vector_rtn", "closest_approach"} or found:
            print("self-test failed", found, names)
            return 1
        print("self-test ok")
        return 0
    for line in found:
        print(line)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
