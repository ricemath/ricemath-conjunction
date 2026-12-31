# Language coverage

Each language of this library should have the same functions as the C header. This page lists the
functions that a language does not have, with the reason. A function that is not on this page and
that a language still lacks is on the list `tools/language_gaps.txt`. Other tasks write those
functions. The check `tools/check_language_functions.py` runs in the gate and fails when a function
is missing and is on neither list.

| language | function | reason |
| --- | --- | --- |
| wasm | `*_ratio` | The forms of this language come with its own task. |
| wasm | `*_i64` | The forms of this language come with its own task. |
| python | `*_ratio` | The forms of this language come with its own task. |
| python | `*_i64` | The forms of this language come with its own task. |
| go | `*_ratio` | The forms of this language come with its own task. |
| go | `*_i64` | The forms of this language come with its own task. |
| ada | `*_ratio` | The forms of this language come with its own task. |
| ada | `*_i64` | The forms of this language come with its own task. |
| r | `*_ratio` | The forms of this language come with its own task. |
| r | `*_i64` | The forms of this language come with its own task. |
| java | `*_ratio` | The forms of this language come with its own task. |
| java | `*_i64` | The forms of this language come with its own task. |
| csharp | `*_ratio` | The forms of this language come with its own task. |
| csharp | `*_i64` | The forms of this language come with its own task. |
| fortran | `*_ratio` | The forms of this language come with its own task. |
| fortran | `*_i64` | The forms of this language come with its own task. |
| cobol | `*_ratio` | The forms of this language come with its own task. |
| cobol | `*_i64` | The forms of this language come with its own task. |
| perl | `*_ratio` | The forms of this language come with its own task. |
| perl | `*_i64` | The forms of this language come with its own task. |
| matlab | `*_ratio` | The forms of this language come with its own task. |
| matlab | `*_i64` | The forms of this language come with its own task. |
| excel | `*_ratio` | The forms of this language come with its own task. |
| excel | `*_i64` | The forms of this language come with its own task. |
| excel-xll | `*_ratio` | The forms of this language come with its own task. |
| excel-xll | `*_i64` | The forms of this language come with its own task. |
