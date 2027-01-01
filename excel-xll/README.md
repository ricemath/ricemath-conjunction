# Excel XLL add-in

The XLL provides local calculations in 64-bit Excel for Windows desktop.
See the [installation and function guide](../docs/excel-xll.md) and the
[worksheet examples](../docs/pages/excel-xll-examples.md).

| Excel function | C function | Result |
| --- | --- | --- |
| `CONJUNCTION.VERSION()` | `rm_conjunction_version()` | The linked C library version as text. |

`CONJUNCTION.VERSION()` takes no arguments. Its result has no units or
uncertainty form. It uses the same thread-local result storage as the other
worksheet functions.

The host double in `tests/harness.c` checks registration, no-argument calling,
and exact agreement with the C version string, including repeated calls.
Run its focused check with `harness.exe ricemath_conjunction.xll --version`.
The normal harness run also includes this check and the numerical fixture replay.
