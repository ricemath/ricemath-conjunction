Repair retained review failures without changing the task plan or existing API behavior.
Inspect API-name coverage and the generated C header dependency, then make the smallest source fixes.
Run focused regression tests and relevant lint commands; leave the full gate to factory merge tests.
API-name suffix coverage is already fixed on this head. Both C headers must remain standalone; test the include-cycle lint before adding conditional cross-includes in their generators.
