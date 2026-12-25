"""Coverage of the uncertainty forms in excel-xll/ (standard library only).

Reads the C header capi/include/ricemath_conjunction_uncertain.h at run time and lists each
function that has a `_u` or `_propagate` form (the `_f32` form counts with its f64 form). Each such
function must have a `UDFU(<name>, ...)` line in excel-xll/src/udf_list_u.h (the `_U` form), or be
in EXEMPT with a reason. A reason that is empty or says the work is not written yet fails the check.
`--self-test` copies excel-xll/ to a temporary folder, removes one form there and proves the check
fails.
"""
import pathlib
import re
import shutil
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_conjunction_uncertain.h"
UDF_REL = pathlib.Path("src/udf_list_u.h")

# Function name -> reason why it cannot have a _U form in Excel. Empty: every function has one.
_STATES = (
    "the _U layout reads at most one 5-cell range and returns at most 3 output rows; "
    "this function takes state or covariance ranges of {n} numbers and returns {m} outputs"
)
EXEMPT: dict[str, str] = {
    "closest_approach": _STATES.format(n=12, m=3),
    "encounter_frame": _STATES.format(n=12, m=9),
    "rtn_frame": _STATES.format(n=6, m=9),
    "cov_rtn_to_inertial": _STATES.format(n=12, m=6),
    "cov_inertial_to_rtn": _STATES.format(n=12, m=6),
    "encounter_plane_rtn": _STATES.format(n=24, m=5),
    "encounter_plane": _STATES.format(n=24, m=5),
    "relative_state_rtn": _STATES.format(n=12, m=6),
    "miss_vector_rtn": _STATES.format(n=12, m=3),
    "ellipsoid_entry_exit": _STATES.format(n=9, m=2),
    "ellipsoid_duration": _STATES.format(n=9, m=1),
    "mahalanobis_2d": (
        "the _U shapes with a 5-cell range all take a radius argument and this function has none"
    ),
}


def c_functions(text: str) -> set[str]:
    """Return the base names that have a `_u` or `_propagate` form in the header text."""
    pattern = r"\brm_conjunction_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\s*\("
    return {m.group(1) for m in re.finditer(pattern, text)}


def xll_functions(xll_dir: pathlib.Path) -> set[str]:
    """Return the C names that have a UDFU line in the given excel-xll folder."""
    text = (xll_dir / UDF_REL).read_text()
    return set(re.findall(r"^UDFU\(\s*([a-z0-9_]+)\s*,", text, re.MULTILINE))


def problems(c_names: set[str], xll_names: set[str], exempt: dict[str, str]) -> list[str]:
    """Return one message for each coverage fault."""
    out = []
    for name in sorted(c_names):
        if name in exempt:
            reason = exempt[name].strip()
            if not reason or "not written" in reason.lower() or "todo" in reason.lower():
                out.append(f"{name}: exempt without a valid reason")
        elif name not in xll_names:
            out.append(f"{name}: has an uncertainty form in C and no _U form in excel-xll/")
    out.extend(
        f"{name}: exempt but has no uncertainty form in C"
        for name in sorted(exempt)
        if name not in c_names
    )
    return out


def main() -> int:
    """Run the check or the self-test and return the exit code."""
    c_names = c_functions(HEADER.read_text())
    if len(c_names) < 18:
        print(f"coverage: only {len(c_names)} functions found in the C header", file=sys.stderr)
        return 1
    if "--self-test" in sys.argv:
        victim = min(n for n in c_names if n not in EXEMPT)
        with tempfile.TemporaryDirectory() as tmp:
            copy = pathlib.Path(tmp) / "excel-xll"
            shutil.copytree(ROOT / "excel-xll", copy)
            path = copy / UDF_REL
            lines = path.read_text().splitlines(keepends=True)
            keep = [ln for ln in lines if not ln.startswith(f"UDFU({victim},")]
            path.write_text("".join(keep))
            found = problems(c_names, xll_functions(copy), EXEMPT)
        if len(keep) == len(lines) or not any(f"{victim}:" in m for m in found):
            print("coverage self-test: removing a form did not fail the check", file=sys.stderr)
            return 1
        bad = ({"x": " "}, {"x": "not written yet"})
        if not all(problems({"x"}, set(), reasons) for reasons in bad):
            print("coverage self-test: a bad reason did not fail the check", file=sys.stderr)
            return 1
        print(f"coverage self-test: ok (removed {victim})")
        return 0
    found = problems(c_names, xll_functions(ROOT / "excel-xll"), EXEMPT)
    for line in found:
        print("coverage: " + line, file=sys.stderr)
    if not found:
        print(f"coverage: {len(c_names)} functions, {len(EXEMPT)} exempt")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
