# C library

Include `ricemath_conjunction.h` and link the C library. See the [C API page](../docs/c-api.md).

## Number types

The plain functions take `double`. The `_f32` functions take and return `float`,
including the fields of their `_f32` structs. They run the native f32 core.
The `_ratio` functions take `rm_ratio { int64_t num; int64_t den; }` for each real
input. A denominator of zero is an error. The `_i64` functions take `int64_t`;
an `int32_t` converts to this input without loss.

Use `_i64` for integer inputs because C silently converts `int64_t` to `double`,
including values above 2^53. Rounded forms reject integers that double cannot
represent, including 9007199254740993, also when supplied as a ratio with denominator 1.
Other ratios round once to double. All ratio forms currently in the index are
rounded: they return the plain function's double or result struct. An exact form,
when present in the index, requires a checked `rm_ratio` result; there are none now.

For example, each call below returns status 0 and writes 0.5 to its output:

```c
float single;
double plain, ratio, integer;
rm_conjunction_normal_upper_tail(0.0, &plain, NULL);
rm_conjunction_normal_upper_tail_f32(0.0f, &single, NULL);
rm_conjunction_normal_upper_tail_ratio((rm_ratio){0, 1}, &ratio, NULL);
rm_conjunction_normal_upper_tail_i64(INT64_C(0), &integer, NULL);
```

The standard header includes `ricemath_conjunction_numbers.h`. Encounter inputs
use caller-owned `rm_conjunction_encounter_ratio` or `rm_conjunction_encounter_i64`
structs, with the five fields in the same order as the plain encounter. No call
allocates memory. The output and detail-pointer rules are the same as the plain calls;
errors leave outputs unchanged. Native f32 overflow returns an error.

The [C number-form coverage](../docs/c-number-forms.md) names every function without a form
and explains the missing structured, pointer or array adapter. A dash in the shared
index creates no C form. The generator check rejects a missing supported form.
All calls keep their state in caller-owned memory and can run on any thread.

