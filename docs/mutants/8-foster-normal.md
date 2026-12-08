Mutants not caught before this row: 24; killed by this row: 2; listed as equivalent: 22.

# Mutants of foster, normal, square and gauss2 (row 8)

Source: the mutant list of cargo-mutants 27.1.0 at commit 83ca599fdb; the lines are the same at the head of
this row. cargo-mutants was not run again in this row (the run was not allowed). The two killed mutants were
checked by hand: each change makes its test fail. The equivalent entries were checked by reading the code.

## Killed

Both tests are in `src/foster.rs`, because the items are private. Earlier rows listed both mutants as
equivalent; these inputs tell them from the real code.

| Location | Mutation | Test |
| --- | --- | --- |
| src/foster.rs:127:41 (`ChordSeries::mass`) | `*` to `/` | `cached_chord_series_stops_by_a_limit_relative_to_the_sum` |
| src/foster.rs:177:31 (`Disk::break_points`) | `<` to `>` | `break_points_underflowed_offsets_keep_negative_zero_first` |

## Equivalent

In the reasons below, "same bits" means that `normal_centred` gives the same bits as the cached series
(`cached_chord_series_matches_normal_mass_on_a_dense_grid` in `src/foster.rs` checks this).

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/foster.rs:155:40 (`Disk::integrand`) | `*` to `+` | `half + 8 <= 1` is false for the positive `half` of a node, and `normal_centred` gives the same bits. |
| src/foster.rs:155:40 | `*` to `/` | A cache exists only when `max_half * 8 <= 1` and `half <= max_half`, so `half / 8 <= 1` and `half * 8 <= 1` are both true. |
| src/foster.rs:155:53 | `<=` to `>` | The test is false whenever a cache exists, and `normal_centred` gives the same bits. |
| src/foster.rs:155:84 | `*` to `+` | The mutant reads the cache only where the series conditions also hold, and elsewhere `normal_centred` gives the same bits. |
| src/foster.rs:155:84 | `*` to `/` | `half <= 1/8` here, so `abs(centre) / half <= 1` implies `abs(centre) * half <= 1`, and elsewhere `normal_centred` gives the same bits. |
| src/foster.rs:155:91 | `<=` to `>` | `abs(centre) * half <= 1` whenever a cache exists, so the test is false and `normal_centred` gives the same bits. |
| src/foster.rs:179:33 (`Disk::break_points`) | `<` to `<=` | At `x = 1` the added `asin(1)` has the bits of the `pi / 2` padding that it replaces, and at most 28 of the 40 slots are used. |
| src/foster.rs:184:36 | `+` to `-` | The offsets are symmetric and each accepted angle is positive, so the sorted array has the same values. |
| src/foster.rs:278:24 (`pc_foster`) | delete `-` | The chord mass is even in `centre` (even Hermite terms, mirrored `erfc` branches), and `break_points` uses `abs(zp)`. |
| src/foster.rs:279:22 | `/` to `*` | `max_half` only decides whether a cache exists, and `normal_centred` gives the same bits. |
| src/foster.rs:280:36 | `*` to `+` | No cache is made, and `normal_centred` gives the same bits. |
| src/foster.rs:280:36 | `*` to `/` | `integrand` repeats the series conditions before it reads a cache, so a changed choice of cache gives the same bits. |
| src/foster.rs:280:49 | `<=` to `>` | `integrand` repeats the series conditions before it reads a cache, so a changed choice of cache gives the same bits. |
| src/foster.rs:280:59 | `&&` to `\|\|` | `integrand` repeats the series conditions before it reads a cache, so a changed choice of cache gives the same bits. |
| src/foster.rs:280:75 | `*` to `+` | `integrand` repeats the series conditions before it reads a cache, so a changed choice of cache gives the same bits. |
| src/foster.rs:280:75 | `*` to `/` | `integrand` repeats the series conditions before it reads a cache, so a changed choice of cache gives the same bits. |
| src/foster.rs:280:86 | `<=` to `>` | `integrand` repeats the series conditions before it reads a cache, so a changed choice of cache gives the same bits. |
| src/gauss2.rs:79:34 (`principal_2d`) | `>` to `>=` | At `var_major = 0` the numerator is zero, and `Float::max` (`if self > other`) turns the NaN `0 / 0` into the same `+0`. |
| src/normal.rs:218:25 (`normal_upper_quantile`) | `>` to `>=` | Only `tail = 1/4` changes its start point, and for this one input the iteration returns the same bits from both starts (run by hand in rows 4 and 5, not repeated here). |
| src/normal.rs:237:31 | `>` to `>=` | `q = 1/2` returns before the loop, so this comparison never sees it. |
| src/square.rs:94:35 (`pc_equal_area_square`) | delete `-` | `normal_centred` is even in its centre. |
| src/square.rs:95:35 | delete `-` | `normal_centred` is even in its centre. |

The real code showed no defect.
