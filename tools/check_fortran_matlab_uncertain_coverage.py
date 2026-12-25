"""Coverage of the uncertainty forms in fortran/ and matlab/ (standard library only).

Reads the C header capi/include/ricemath_conjunction_uncertain.h and lists each function that has a
`_propagate` form. Each must have a `<name>_m` subroutine in fortran/src/ricemath_conjunction.f90,
and a row in matlab/generated/ricemath_conjunction_mex_table.h,
or be in the EXEMPT tables with a reason.
Run `--self-test` to prove that the check fails when one form is removed.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_conjunction_uncertain.h"
FORTRAN = ROOT / "fortran/src/ricemath_conjunction.f90"
MATLAB = ROOT / "matlab/generated/ricemath_conjunction_mex_table.h"

# C name -> reason why the language cannot offer the form.
EXEMPT_FORTRAN: dict[str, str] = {}
EXEMPT_MATLAB: dict[str, str] = {}


def c_functions(text: str) -> set[str]:
    """Return the base names that have a `_propagate` form in the header text."""
    pattern = r"\brm_conjunction_([a-z0-9_]+?)_propagate\s*\("
    return {m.group(1) for m in re.finditer(pattern, text)}


def problems(c_names: set[str], fortran_text: str, matlab_text: str) -> list[str]:
    """Return one message for each coverage fault."""
    out = []
    table = matlab_text.rsplit("propagations[]", maxsplit=1)[-1]
    for name in sorted(c_names):
        if name not in EXEMPT_FORTRAN and f"subroutine {name}_m(" not in fortran_text:
            out.append(f"{name}: has an uncertainty form in C and none in fortran/")
        if name not in EXEMPT_MATLAB and f'{{"{name}", ' not in table:
            out.append(f"{name}: has an uncertainty form in C and none in matlab/")
    return out


def self_test(c_names: set[str], fortran_text: str, matlab_text: str) -> bool:
    """Return True when a copy without two functions is caught by name and the real folders pass."""
    broken_f = fortran_text.replace("subroutine miss_vector_rtn_m(", "subroutine x(")
    broken_m = matlab_text.replace('{"closest_approach", 12, 3,', '{"x", 12, 3,')
    names = {p.split(":")[0] for p in problems(c_names, broken_f, broken_m)}
    return names == {"miss_vector_rtn", "closest_approach"}


def main() -> int:
    """Check fortran/ and matlab/ against the C header; with --self-test, check the check."""
    c_names = c_functions(HEADER.read_text())
    texts = (FORTRAN.read_text(), MATLAB.read_text())
    found = problems(c_names, *texts)
    if "--self-test" in sys.argv:
        ok = self_test(c_names, *texts) and not found
        print("self-test ok" if ok else f"self-test failed {found}")
        return 0 if ok else 1
    print("\n".join(found))
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
