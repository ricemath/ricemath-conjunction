# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the oracle environment of the
ricemath projects; no package is installed for this repository). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the defining relations in mpmath at 60 digits; `mpmath.quad` with break points on the principal axes for Foster, the series with `mpmath.gammainc` for Chan), route S (an independent mpmath calculation: `mpmath.findroot`, the Gram-Schmidt frame, `mpmath.eigsy`, the projection `P C P^T`, the conditional normal on the input axes, the Rice density, `mpmath.polyroots`) and route X (numpy and scipy in float64 of the textbook forms). |
| `gen_fixtures.py` | The cases, the input error rows, the condition scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ. It uses 4 worker processes. |

Run from the repository root (about 1 minute):

```
nice -n 10 <python with mpmath, numpy, scipy> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails until
the generator is run again. Function rows do not run it and do not edit this directory.
