# Numbers with an uncertainty

Use a number with an uncertainty when an input comes from a measurement or an orbit fit and you want to know how much the result can change. Each input is a pair: the value and its standard deviation (`std_dev`). The result is a value, a `std_dev` and, sometimes, a warning.

A `std_dev` is the size of the usual error of one input. It has the unit of the input. For a temperature or a time it is a difference. A `std_dev` of 0 means that the input is exact. If all inputs are exact, the `std_dev` of the result is 0.
Do not use it when you only want the plain number. The plain call is enough then.

## Without uncertainty nothing changes

The plain call keeps its name, its arguments, its result type and its speed. There is no new argument. You install nothing more. If you never use the uncertain form, you do not see it.
The value of an uncertain result has the same bits as the plain result.

## The plain call and the uncertain call, side by side

The example uses `pc_foster`, the most used function. The `Measured` type is shared by the ricemath libraries, so a value made for another library goes into these functions with no conversion. To go from the plain call to the uncertain call, give one `Measured::new(value, std_dev)` for each input, in the order of the plain function. The Rust form has the suffix `_u`.

| Plain | Uncertain |
|---|---|
| `pc_foster(e, r)` | `pc_foster_u(xm, zm, sxx, sxz, szz, r)`, each argument a `Measured` |

```rust
use ricemath_conjunction::foster::pc_foster_u;
use ricemath_conjunction::{Encounter, Measured, pc_foster};
use std::io::Write;
let e = Encounter {
    xm: 3.0_f64,
    zm: 0.0,
    sxx: 4.0,
    sxz: 0.0,
    szz: 1.0,
};
let plain = pc_foster(e, 0.5)?;
let m = |value: f64, std_dev: f64| Measured::new(value, std_dev);
let measured = pc_foster_u(
    m(3.0, 0.1)?,
    m(0.0, 0.1)?,
    m(4.0, 0.2)?,
    m(0.0, 0.0)?,
    m(1.0, 0.05)?,
    m(0.5, 0.01)?,
)?;
writeln!(std::io::stdout(), "plain: {plain:.6e}")?;
let line = format!(
    "measured: {:.6e} +/- {:.3e}",
    measured.value, measured.std_dev
);
writeln!(std::io::stdout(), "{line}")?;
assert_eq!(line, "measured: 1.986792e-2 +/- 1.824e-3");
assert_eq!(plain.to_bits(), measured.value.to_bits());
assert!(measured.std_dev > 0.0);
Ok(())
```

Output:

```text
plain: 1.986792e-2
measured: 1.986792e-2 +/- 1.824e-3
```

In Python the same name takes uncertain numbers: `rc.normal_quantile(0.3)` is the plain call and `rc.normal_quantile(Measured(0.3, 0.01))` is the uncertain call. The Python README has a full example.
In C# the same name takes measured numbers: `Conjunction.NormalQuantile(0.3)` is the plain call and `Conjunction.NormalQuantile(new Measured(0.3, 0.01))` is the uncertain call; `Measured.Exact(x)` is an exact input. The C# README has a full example.
In JavaScript, Perl and MATLAB the inputs count as independent.

## Warnings

A warning `near_limit` means that the input value plus or minus 2 standard deviations leaves its valid range. You still get the full result, and the warning names the input. It is not a failure. A value outside the range is an error, as in the plain call.

```rust
use ricemath_conjunction::{Measured, foster::pc_foster_u};
use std::io::Write;
let m = |value: f64, std_dev: f64| Measured::new(value, std_dev);
let near = pc_foster_u(
    m(3.0, 0.1)?,
    m(0.0, 0.1)?,
    m(4.0, 0.2)?,
    m(0.0, 0.0)?,
    m(1.0, 0.05)?,
    m(0.5, 0.3)?,
)?;
writeln!(std::io::stdout(), "{near}")?;
assert_eq!(
    near.to_string(),
    "0.019867922605577473 +/- 0.023407570181102323 (warning: near_limit: r)"
);
Ok(())
```

Output:

```text
0.019867922605577473 +/- 0.023407570181102323 (warning: near_limit: r)
```

Near a corner, a place where the formula changes but the value does not jump, the larger `+/-` is given with the warning.

## An output that is unavailable

At a jump, the value of an output changes by more than its `std_dev` when you cross the place where the formula changes. A `+/-` would be wrong there, so that output is unavailable and the reason is given. The other outputs of the call are normal. A function with one output gives an error. To get a number, move the input away from the jump or use a smaller `std_dev`. For example, `principal_2d` has an angle that is unavailable when the two variances are equal.

## Correlated inputs

The `_u` form takes the inputs as independent. When two inputs have the same source, use the `_propagate` form. It takes arrays of values and standard deviations and a correlation matrix, and gives the full gradient. A correlation matrix is symmetric, has ones on its diagonal and is not negative.

## The method is first order

The result uses the first derivative of the function at the value of each input. It is a good guide when the `std_dev` is small, compared with the scale on which the function changes. It does not give the exact spread of a strongly curved function.

See [the functions page](../pages/functions.md#numbers-with-uncertainty) for each function: its limits, its corners and its jumps. Go back to the [guide index](index.md).

## Release notes

This page is new in this release. The plain calls are the same as before.

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
