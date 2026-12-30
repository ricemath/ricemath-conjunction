# Language coverage

Each language of this library should have the same functions as the C header. This page lists the
functions that a language does not have, with the reason. A function that is not on this page and
that a language still lacks is on the list `tools/language_gaps.txt`. Other tasks write those
functions. The check `tools/check_language_functions.py` runs in the gate and fails when a function
is missing and is on neither list.

| language | function | reason |
| --- | --- | --- |
