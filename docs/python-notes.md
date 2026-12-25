# pyrmathconjunction: notes for Python users

## Number types

A single number can be any value that `float()` accepts.
This includes `int`, `float`, `Fraction` and `Decimal`.
It also includes `bool` and numeric text, so check your data types before a call.

```python
from fractions import Fraction

import pyrmathconjunction as rc

assert rc.normal_upper_tail(1) == rc.normal_upper_tail(Fraction(1, 1))
```

## Single precision

Each calculation has a second form with the suffix `_f32`.
This form rounds the inputs to single precision and calculates in single precision.
The result is a Python `float`.

```python
import pyrmathconjunction as rc

print(rc.normal_upper_tail(0.1), rc.normal_upper_tail_f32(0.1))
```

## Sequences and buffers

You can give a package dataclass or a sequence of its fields in the same order.
Each vector in a state must be a `tuple`. A `list` or an array there raises `TypeError`.
A `Cov3`, `Encounter` or `Vec3` input can also be a one-dimensional buffer of C doubles or floats.
Examples are `array.array("d", ...)` and a `memoryview` of it.

```python
import array

import pyrmathconjunction as rc

encounter = array.array("d", [0, 0, 1, 0, 1])
assert rc.pc_foster(encounter, 0.3) == rc.pc_foster((0, 0, 1, 0, 1), 0.3)
```

## Short and long inputs

Too many fields raise an error.
The conversion does not reject missing fields; it sets them to zero.
Give every field, because a zero can cause a wrong result or an unexpected error.

## Results

A result is a `float` or a frozen dataclass such as `Approach`, `Frame`, `Pair` or `Vec3`.
You cannot change the fields of a result.

## NaN and infinity

The functions check their inputs. A rejected value raises `InvalidInputError`.
Some functions accept infinity.

```python
import math

import pyrmathconjunction as rc

assert rc.normal_interval(-math.inf, math.inf) == 1.0
try:
    rc.normal_upper_tail(math.nan)
except rc.InvalidInputError as error:
    print(error.name, error.reason)
```

## Exceptions

A failed calculation raises a subclass of `ConjunctionError`.

| Exception | Also a | Rust error | C status kind |
| --- | --- | --- | --- |
| `InvalidInputError` | `ValueError` | `Error::InvalidInput` | 1 |
| `NoValueError` | `ArithmeticError` | `Error::NoValue` | 2 |
| `NoConvergenceError` | `ArithmeticError` | `Error::NoConvergence` | 3 |
| `NullPointerError` | `ValueError` | none (native layer) | 4 |
| `PanicError` | `RuntimeError` | none (native layer) | 5 |
| `UnknownError` | `RuntimeError` | none (native layer) | any other |

The exception has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
The field `position` is the index of the rejected argument, from zero, or `None`.
A wrong argument type can raise `TypeError` or another Python error instead.

## Keyword arguments

You can give each argument by position or by name.
No argument has a default value.
Use `inspect.signature()` to see the names.

```python
import pyrmathconjunction as rc

print(rc.pc_foster(r=0.3, e=rc.Encounter(0, 0, 1, 0, 1)))
```

## Threads and the GIL

The compiled module converts the inputs and then releases the GIL for the calculation.
The `ctypes` layer also releases the GIL while the C function runs.
The repository tests compare calls from eight threads with serial calls.

## The compiled module and the ctypes layer

The package imports the compiled pyo3 module when it can. The wheel contains this module.
Otherwise the package uses the `ctypes` layer over the C library.
The private name `_compiled` shows which one is in use. `None` means the `ctypes` layer.

```python
import pyrmathconjunction as rc

print(rc._compiled)
print(rc.__version__)
```

## Differences from the Rust API

- All functions are in one module, `pyrmathconjunction`.
- Rust selects the precision with a type. Python uses the `_f32` suffix.
- Rust returns a `Result`. Python returns the value or raises an exception.
- A Rust pair of numbers is a `Pair` with the fields `lo` and `hi`.
- A Rust array of three numbers is a `Vec3` with the fields `x`, `y` and `z`.
- The package does not convert units. Use one length unit and one time unit in each call.
- Angles are in radians.

## Source package and free-threaded wheels

The source package is made by `maturin sdist` and holds the Rust sources, the lock file and both licence files, but no built C library. The pyo3 module keeps every exported C function (the list in `python/pyo3/src/keep.rs` is made by `tools/gen_keep.py` from the C headers), so the ctypes layer loads the module file as its last choice.
The free-threaded wheel is built with `--no-default-features --features free-threaded`, which drops abi3 and declares the module with `gil_used = false`.
Both are built by `.github/workflows/wheels.yml` under artifact names that start with `extra-`, so the publish job does not take them.

