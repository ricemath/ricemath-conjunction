"""Fresh exact-input O/S/X for both near-singular correlation signs (D3.5).

Calls the existing independent oracle definitions and bound construction;
no library under test is imported. Each caller type is rounded independently.
"""
import importlib
import platform
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
fresh = importlib.import_module("fresh_points")


def main() -> None:
    """Write every encounter consumer and each result field with unchanged bounds."""
    modules = tuple(importlib.import_module(n) for n in
                    ("formulas", "gen_pc_shape", "gen_pc_dilution"))
    generator = importlib.import_module("gen_fixtures")
    fns = {fn.name: fn for fn in generator.build()}
    seen = fresh.osx_fixture_tuples()
    lines = [(f"# tools/sverif/correlation_points.py; Python {platform.python_version()}; "
              f"mpmath {fresh.mp.__version__}; numpy {fresh.np.__version__}; "
              f"scipy {fresh.scipy.__version__}; O/S 60 digits"),
             "# type function args O upstream(-) variant scale k S X",
             ("# Bounds and independent routes: fresh_points.py::pc_case_rows/osx_lines; "
              "correlation magnitude 1-2^-12, eigenvalue ratio 8191")]
    for dtype, tag in ((fresh.np.float64, "f64"), (fresh.np.float32, "f32")):
        for sign in (-1, 1):
            raw = [0.013, sign*0.007, 1, sign*(1-2**-12), 1, 0.0017]
            for name in fresh.PC_NAMES:
                rows = fresh.pc_case_rows(name, raw, dtype, modules)
                for row in rows:
                    c = row.split("\t")
                    assert (name, tuple(float(v) for v in c[2].split())) not in seen
                lines.extend(rows)
            for name in ("mahalanobis_2d", "pc_small_radius"):
                typed = [float(dtype(v)) for v in raw[:5 if name == "mahalanobis_2d" else 6]]
                assert (name, tuple(typed)) not in seen
                fn = fns[name]
                with fresh.mp.workdps(60):
                    a = [fresh.mp.mpf(v) for v in typed]
                    o = fn.o(*a)
                    s = fn.s(*a)
                    x = fn.x(*typed)
                    scale = generator.scales(fn, a, {"-": o})["-"]
                    assert abs(s-o) <= fresh.mp.mpf("1e-30") * scale
                    assert abs(fresh.mp.mpf(float(x))-o) <= fresh.mp.mpf("1e-6") * scale
                    text = " ".join(repr(v) for v in typed)
                    lines.append("\t".join([tag, name, text, fresh.mp.nstr(o, 60), "-", "-",
                                           fresh.mp.nstr(scale, 17), str(fn.k),
                                           fresh.mp.nstr(s, 60), repr(float(x))]))
    (fresh.ROOT / "tests/sverif/generated/correlation_points.tsv").write_text("\n".join(lines)+"\n")


if __name__ == "__main__":
    main()
