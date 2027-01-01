# Exact numbers in Rust

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant such as pi or
ln 10. Round it to the float type once only.

The owner rule has these parts:

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never rounded decimal text.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and `cbrt`
   for `1/3`. For another fixed `p/q`, use `pow` with one constant.
e. Take mathematical constants from `core::f64::consts` (or `f32`), or use one
   constant with 17 significant digits and its exact formula in a comment.
   Write all digits of a number defined by a standard.
f. Write a power of ten as `1eN`, with nonnegative N. Divide by a positive power
   instead of multiplying by a negative power: `x / 1e7`.
g. A measured, fitted, or chosen number is not exact. Write it as the source
   prints it and mark it `cited`.

## Check and marks

Run `python3 -I tools/check_exact_numbers.py --self-test` for the in-memory
regression cases and `python3 -I tools/check_exact_numbers.py` for the scope.
The gate runs both through `tools/gate.d/15-exact-numbers.sh`.

The check reads the files listed in `tools/exact_scope.txt`, relative to the
repository root, and stops on a missing file. It checks Rust code before the
first line `#[cfg(test)]`. Comments (including nested block comments), strings,
raw strings, and character literals are ignored. Lifetimes remain code.
Integers, base-prefixed integers, tuple fields, ranges, and integer method calls
are not decimal literals.

A decimal literal is accepted if its exact decimal value is an integer or its
reduced denominator is a power of two. Underscores and float suffixes do not
change the value. Thus `0.125` passes and `0.1` needs a fraction or a mark.
This lexical check does not prove algebraic simplification, the minimum number
of roundings, exponent choice, or the semantic validity of a citation. Those
parts of the rule also require review.

Only a mark at the start of a `//` comment is recognized:

- `// cited: <source>` permits measured, fitted, or chosen numbers on that line.
- `// cited-begin: <source>` through `// cited-end` permits such numbers in a block.
- `// exact-ok: <reason>` permits an algorithm tolerance or limit on that line;
  it must never excuse a number in a formula.
- `// exact-ok-begin: <reason>` through `// exact-ok-end` permits only a table of
  mathematical constants under part e. Give the formula or generator as the reason.

A source or reason must contain text after the colon, even on a line with no
literal. A comment such as `// note: cited: source` is not a mark. Ending a block
ends its exemption. Mark validity beyond these lexical rules requires review.

## Initial scope

The scope contains **19** passing hand-written Rust source files out of **23**
tracked files outside generated folders. No Rust source was changed and no
existing decimal literal was corrected. A task adding a source file with new
functions must add its path to `tools/exact_scope.txt`.

These hand-written files remain outside the scope for a later task:

| File | Refused literals | Existing literal |
|---|---:|---|
| `src/foster.rs` | 1 | `1e-13` |
| `src/normal.rs` | 1 | `0.01` |
| `src/screen.rs` | 1 | `0.01` |
| `src/uncertain_geometry.rs` | 1 | `1e-6` |

The ten tracked Rust files under `src/generated/` also remain outside the scope:
`alfano.rs`, `batch.rs`, `chan.rs`, `distance3.rs`, `foster.rs`, `gauss2.rs`,
`normal.rs`, `screen.rs`, `square.rs`, and `monte_carlo.rs`.
They are generated files, so refused literals were not counted for them.
