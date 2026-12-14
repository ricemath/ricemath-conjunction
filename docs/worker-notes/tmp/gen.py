def sec(name, plain, call, inp, base):
    return f"""### `{name}`

**In plain words:** {plain}

**Call:** `{call}`

**Inputs:** {inp}

**Result:** Each lane holds the result or error of `{base}`, with the same bits.

**Errors:** `BatchError` if a slice length differs. Nothing is written.

**Example:** See the Rust docs of `{name}`.

**Method:** It calls `{base}` for each lane, in chunks of at most 64 lanes.

"""


s = sec("apsis_gap_batch", "Height gap of many orbit pairs in one call.",
        "apsis_gap_batch(a1, e1, a2, e2, out) -> Result<(), BatchError>",
        "slices as in `apsis_gap`, all of the length of `out`.", "apsis_gap")
s += sec("encounter_duration_batch", "Time inside a screening sphere for many passes in one call.",
         "encounter_duration_batch(miss, speed, d, out) -> Result<(), BatchError>",
         "slices as in `encounter_duration`, all of the length of `out`.", "encounter_duration")
s += sec("mahalanobis_2d_batch", "Miss distance in standard deviations for many encounters in one call.",
         "mahalanobis_2d_batch(e, out) -> Result<(), BatchError>",
         "a slice of encounters, of the length of `out`.", "mahalanobis_2d")
s += """### `batch_kernel`

**In plain words:** The name of the batch kernel.

**Call:** `batch_kernel() -> &'static str`

**Inputs:** none.

**Result:** The text `scalar`.

**Errors:** none.

**Example:** See the Rust docs of `batch_kernel`.

**Method:** It returns a fixed text.

"""
p = "README.md"
L = open(p).read().split("\n")
open(p, "w").write("\n".join(L[:884]) + "\n" + s + "\n".join(L[993:]))

f = ""
for n, plain, inp in [
    ("apsis_gap_batch", "Height gap of many orbit pairs in one call.", "The slices of `apsis_gap`, of the length of `out`."),
    ("encounter_duration_batch", "Time inside a screening sphere for many passes in one call.", "The slices of `encounter_duration`, of the length of `out`."),
    ("mahalanobis_2d_batch", "Miss distance in standard deviations for many encounters in one call.", "A slice of encounters, of the length of `out`."),
]:
    b = n[:-6]
    f += f"""### {n}

**In plain words:** {plain}

**Inputs:** {inp} `out` gets one result for each lane.

**Result:** Each lane holds the result or error of `{b}`, with the same bits.

**It fails when:** a slice length differs (`BatchError`, nothing is written).

**Method:** It calls `{b}` for each lane, in chunks of at most 64 lanes.

"""
f += """### batch_kernel

**In plain words:** The name of the batch kernel.

**Result:** The text `scalar`.

**It fails when:** it never fails.

**Method:** It returns a fixed text.

"""
p = "docs/pages/functions.md"
L = open(p).read().split("\n")
open(p, "w").write("\n".join(L[:262]) + "\n" + f + "\n".join(L[314:]))
