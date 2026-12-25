"""Coverage of the uncertainty forms in ada/ (standard library only).

Reads the C header capi/include/ricemath_conjunction_uncertain.h and lists each function that has a
`_u` or `_propagate` form (the `_f32` form counts with its f64 form). Each such function must have a
measured overload (a `function <Name>` in an `ada/src/*_measured.ads` file), or be in EXEMPT with a
reason. PENDING lists functions whose Ada form is not written yet: it is not a reason, it only keeps
the gate honest while the work is in progress, and the check fails when a pending name is already
written (remove it from the list) so the list cannot go stale.
Run `--self-test` to prove that the check fails when one form is removed.
"""
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_conjunction_uncertain.h"

# Function name -> reason why it cannot have an uncertainty form in Ada.
EXEMPT: dict[str, str] = {}

# Not written yet (not a reason). Remove a name when its overload is written.
PENDING = [
    "pc_max_small_radius",
    "pc_max_major_axis",
    "pc_max_orientation_scale",
    "pc_orientation_bounds",
    "pc_small_radius_scaled",
    "pc_dilution_scales",
    "closest_approach",
    "encounter_frame",
    "rtn_frame",
    "cov_rtn_to_inertial",
    "cov_inertial_to_rtn",
    "encounter_plane_rtn",
    "encounter_plane",
    "relative_state_rtn",
    "miss_vector_rtn",
    "mahalanobis_2d",
    "ellipsoid_entry_exit",
    "ellipsoid_duration",
]


def c_functions(text: str) -> set[str]:
    """Return the base names that have a `_u` or `_propagate` form in the header text."""
    pattern = r"\brm_conjunction_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\s*\("
    return {m.group(1) for m in re.finditer(pattern, text)}


def ada_functions() -> set[str]:
    """Return the lowercase names of the functions declared in the measured specs."""
    names: set[str] = set()
    for path in (ROOT / "ada/src").glob("*_measured.ads"):
        found = re.finditer(r"^\s*function\s+([A-Za-z0-9_]+)", path.read_text(), re.MULTILINE)
        names.update(m.group(1).lower() for m in found)
    return names


def problems(c_names: set[str], ada_names: set[str]) -> list[str]:
    """Return one message for each coverage fault."""
    out = []
    for name in sorted(c_names):
        if name in ada_names:
            if name in PENDING:
                out.append(f"{name}: written in ada/ but still in PENDING")
        elif name in EXEMPT:
            continue
        elif name not in PENDING:
            out.append(f"{name}: has an uncertainty form in C and none in ada/")
    out.extend(
        f"{name}: listed but has no uncertainty form in C"
        for name in sorted(set(PENDING) | set(EXEMPT))
        if name not in c_names
    )
    return out


def main() -> int:
    """Run the check or the self-test and return the exit code."""
    c_names = c_functions(HEADER.read_text())
    ada_names = ada_functions()
    if len(c_names) < 18:
        print(f"coverage: only {len(c_names)} functions found in the C header", file=sys.stderr)
        return 1
    if "--self-test" in sys.argv:
        victim = min(n for n in c_names if n in ada_names)
        if not problems(c_names, ada_names - {victim}):
            print("coverage self-test: removing a form did not fail the check", file=sys.stderr)
            return 1
        print(f"coverage self-test: ok (removed {victim})")
        return 0
    found = problems(c_names, ada_names)
    for line in found:
        print("coverage: " + line, file=sys.stderr)
    if not found:
        print(f"coverage: {len(c_names)} functions, {len(PENDING)} pending, {len(EXEMPT)} exempt")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
