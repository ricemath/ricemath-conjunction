# Math::RiceMath::Conjunction

Calculate spacecraft conjunction geometry and collision probability.
Use Perl 5.20 or newer and FFI::Platypus.
Get the C library from the [release page](https://github.com/ricemath/ricemath-conjunction/releases).
Set `RICEMATH_CONJUNCTION_LIB` to its full path (`.so`, `.dylib`, or `.dll`).
The Perl tarball does not include the C library.

```sh
cpanm Math::RiceMath::Conjunction
```

```perl
use strict;
use warnings;
use Math::RiceMath::Conjunction qw(normal_interval);
printf "Normal mass: %.12g\n", normal_interval(-1, 1);
```

Read the [Perl guide](https://github.com/ricemath/ricemath-conjunction/blob/HEAD/docs/perl.md).
The licence is MIT OR Apache-2.0. Copyright Kevin J. Rice.
