# Math::RiceMath::Conjunction

Calculate spacecraft conjunction geometry and collision probability.
The module calls the RiceMath C library through FFI::Platypus.
Use Perl 5.20 or newer.

Get a prebuilt C archive from the [release page](https://github.com/ricemath/ricemath-conjunction/releases).
Extract the archive for your platform.
Set `RICEMATH_CONJUNCTION_LIB` to the full path of its shared library.
Linux uses `.so`. macOS uses `.dylib`. Windows uses `.dll`.
The Perl tarball does not include the C library.

Install the Perl module:

```sh
cpanm Math::RiceMath::Conjunction
```

Set the library path before the first function call. For example, on Linux:

```sh
export RICEMATH_CONJUNCTION_LIB=/path/to/libricemath_conjunction_capi.so
```

```perl
use strict;
use warnings;
use Math::RiceMath::Conjunction qw(normal_interval);
printf "Normal mass: %.12g\n", normal_interval(-1, 1);
```

The loader checks the explicit path first.
It then checks optional Alien::RiceMath, installed share folders, optional FFI::CheckLib,
platform library paths, standard library folders, and the checkout release folder.
No optional helper is required.

Read the [Perl guide](https://github.com/ricemath/ricemath-conjunction/blob/HEAD/docs/perl.md).
The licence is MIT OR Apache-2.0. Copyright Kevin J. Rice.
