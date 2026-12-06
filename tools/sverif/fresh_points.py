"""Fresh oracle points for SVERIF: inputs absent from the fixtures, oracle value at 60 digits.

Covers the normal family (normal_upper_tail, normal_upper_quantile, normal_quantile,
normal_interval, normal_centred). Run: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD
[--upstream-src PATH]. Needs mpmath and numpy in the environment (for example a venv under target/).
"""
import argparse
import importlib.util
import pathlib
import sys

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
mp = importlib.import_module("mpmath")
mp.mp.dps = 60
spec = importlib.util.spec_from_file_location("gen_quantile", ROOT / "tools/oracle/gen_quantile.py")
gen_quantile = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gen_quantile)

TAIL_X = [-7.3, -2.71, -0.37, 0.013, 0.61, 1.93, 3.47, 5.9, 9.2]
PROB = [1e-14, 3.3e-7, 0.0173, 0.2371, 0.4999999, 0.5000001, 0.7712, 0.9871, 1 - 3e-9]
INTERVALS = [(-1.7, 0.4), (-0.03, 0.05), (0.7, 2.9), (-6.1, 5.3), (1.0, 1.0000001)]
CENTRED = [(0.3, 0.07), (-2.2, 1.9), (5.5, 0.011), (0.0, 3.1)]


def fixture_inputs() -> set:
    """Input texts of every fixture and data row: a fresh point must not equal one."""
    seen = set()
    for path in [*(ROOT / "tests" / "fixtures").glob("*.tsv"), *(ROOT / "tests" / "data").glob("*.tsv")]:
        for line in path.read_text().splitlines():
            if not line.startswith("#"):
                seen.update(line.split("\t")[:4])
    return seen


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    parser.add_argument("--upstream-src", default=None)
    args = parser.parse_args()
    seen = fixture_inputs()
    rows = []
    for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
        def keep(*values):
            texts = [repr(float(dtype(v))) for v in values]
            return None if any(t in seen for t in texts) else texts
        for x in TAIL_X:
            if (t := keep(x)):
                o = gen_quantile.oracle("normal_upper_tail", mp.mpf(t[0]))
                rows.append((tag, "normal_upper_tail", t, o))
        for p in PROB:
            if (t := keep(p)):
                for name in ("normal_upper_quantile", "normal_quantile"):
                    rows.append((tag, name, t, gen_quantile.oracle(name, mp.mpf(t[0]))))
        for lo, hi in INTERVALS:
            if (t := keep(lo, hi)):
                a, b = (mp.mpf(s) for s in t)
                rows.append((tag, "normal_interval", t, mp.erfc(a / mp.sqrt(2)) / 2 - mp.erfc(b / mp.sqrt(2)) / 2))
        for c, h in CENTRED:
            if (t := keep(c, h)):
                a, b = mp.mpf(t[0]) - mp.mpf(t[1]), mp.mpf(t[0]) + mp.mpf(t[1])
                rows.append((tag, "normal_centred", t, mp.erfc(a / mp.sqrt(2)) / 2 - mp.erfc(b / mp.sqrt(2)) / 2))
    upstream = "none" if args.upstream_src is None else "given"
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    lines = [f"# generator: tools/sverif/fresh_points.py {args.date} mpmath {mp.__version__} upstream {upstream}",
             "type\tfunction\targs\toracle\tupstream"]
    lines += [f"{tag}\t{name}\t{' '.join(t)}\t{mp.nstr(o, 17)}\t-" for tag, name, t, o in rows]
    out.write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
