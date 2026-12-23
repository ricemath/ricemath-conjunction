## C coverage

Every function of the C header has a C# method, except two helpers for C callers.
A C# method throws an exception instead of returning a status code, so these have no use here:
`rm_conjunction_error_kind` `rm_conjunction_error_kind_name`

The Rust batch helpers are outside the C header and outside this binding:

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel.

Use a C# loop for batch calculations.

## Release notes

Version 0.1.0: C# access to the numerical functions of the C library in double and single precision,
with immutable records, error details and the native library version.

## Help

Read the [C# source and tests](https://github.com/ricemath/ricemath-conjunction/tree/main/csharp)
and the [C library page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md).
