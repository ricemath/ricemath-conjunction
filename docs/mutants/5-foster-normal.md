Mutants not caught before this row: 29; killed by this row: 2; listed as equivalent: 27.

# Mutants of foster, normal, screen, square and gauss2

Source: cargo-mutants 27.1.0 at commit d4df6ee621. Lines are those of that commit.

## Killed

| Location | Mutation | Test |
| --- | --- | --- |
| src/screen.rs:216:17 (`ellipsoid_entry_exit`) | `/` to `*` | `tangent_path_with_diagonal_velocity_has_double_root_one` in `tests/mutants_5_foster_normal.rs` |
| src/screen.rs:216:29 (`ellipsoid_entry_exit`) | `/` to `*` | same test; the diagonal velocity gives `A = 2`, so `stable * A = 4` and not 1 |

## Equivalent

The foster rows depend on one code fact: `ChordSeries::mass` gives the same bits as the series branch of
`normal::mass`, which `normal_centred` takes under the same conditions (`cached_chord_series_preserves_normal_mass_bits`
and `cached_chord_series_matches_normal_mass_on_a_dense_grid` in `src/foster.rs` check this). So a change that only
selects the cache or `normal_centred` gives the same bits.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/foster.rs:127:41 (`ChordSeries::mass`) | `*` to `/` | Each stop limit is near one ulp of a sum close to 1, so a term found between the two limits is followed by terms that do not change the rounded sum; with the change made by hand, the dense grid in both precisions found no change of bits. |
| src/foster.rs:155:21 (`Disk::integrand`) | `>=` to `<` | `half = r cos t / s2` is positive at every quadrature node, so the test becomes false and `normal_centred` takes the same series branch. |
| src/foster.rs:155:32 | `&&` to `||` | `half >= 0` is always true, so the cache is used; `half <= max_half` then meets the series conditions that `normal_centred` would test. |
| src/foster.rs:155:40 | `*` to `+` | `half + 8 <= 1` is false, so `normal_centred` takes the same series branch. |
| src/foster.rs:155:40 | `*` to `/` | `half / 8 <= 1` is true whenever `half * 8 <= 1` is, and the cache exists only when `max_half * 8 <= 1` with `half <= max_half`. |
| src/foster.rs:155:53 | `<=` to `>` | `half <= max_half <= 1/8` when the cache exists, so the test is false and `normal_centred` takes the same series branch. |
| src/foster.rs:155:63 | `&&` to `||` | Both sides are true whenever the cache exists, because `half <= max_half` and `abs(centre) * max_half <= 1`. |
| src/foster.rs:155:84 | `*` to `+` | A false test sends the point to `normal_centred`, which gives the same bits as the cache. |
| src/foster.rs:155:84 | `*` to `/` | Either outcome gives the cache bits: a false test sends the point to `normal_centred`, which takes the same series branch. |
| src/foster.rs:155:91 | `<=` to `>` | `abs(centre) * half <= 1` holds when the cache exists, so the test is false and `normal_centred` gives the same bits. |
| src/foster.rs:177:31 (`Disk::break_points`) | `<` to `>` | The offsets {-8, -4, -2, -1, 0, 1, 2, 4, 8} are symmetric, so a reversed sign gives the same set of points, and the array is sorted. |
| src/foster.rs:179:33 | `<` to `<=` | At `x = 1` the new point is `asin(1)`, which has the bits of the `pi/2` padding that it replaces (28 points at most fill 40 slots). |
| src/foster.rs:184:36 | `+` to `-` | `abs(zp) - k s2` over the symmetric offsets is the same set as `abs(zp) + k s2`, and the array is sorted. |
| src/foster.rs:278:24 (`pc_foster`) | delete `-` | The chord mass is even in the centre (even Hermite terms, mirrored erfc/erf branches), and `break_points` uses `abs(zp)`. |
| src/foster.rs:279:22 | `/` to `*` | `max_half` only chooses whether the cache exists, and the cache bits equal the `normal_centred` bits. |
| src/foster.rs:280:36 | `*` to `+` | The cache is not made, and `normal_centred` gives the same bits. |
| src/foster.rs:280:36 | `*` to `/` | More caches are made, but `integrand` uses one only when its own series conditions are true. |
| src/foster.rs:280:49 | `<=` to `>` | A cache made for a wide chord is used only where `integrand` finds the series conditions true, and it has the `normal_centred` bits. |
| src/foster.rs:280:59 | `&&` to `||` | `integrand` checks the series conditions again before it uses the cache. |
| src/foster.rs:280:75 | `*` to `+` | Each outcome only chooses between the cache and `normal_centred`, and the two give the same bits. |
| src/foster.rs:280:75 | `*` to `/` | Each outcome only chooses between the cache and `normal_centred`, and the two give the same bits. |
| src/foster.rs:280:86 | `<=` to `>` | `integrand` checks `abs(centre) * half <= 1` again, so a cache that should not be used is not read. |
| src/gauss2.rs:79:34 (`principal_2d`) | `>` to `>=` | At `var_major = 0` all inputs are 0, and `Float::max` returns 0 for a NaN `0 / 0` (`if self > other`). |
| src/normal.rs:218:25 (`normal_upper_quantile`) | `>` to `>=` | At `tail = 1/4` the Halley steps from 0 and from `sqrt(-2 ln tail)` stop on the same bits (checked by hand with `quantile_at_the_start_point_switch` and `tests/quantile.rs`). |
| src/normal.rs:237:31 | `>` to `>=` | `q = 1/2` returns 0 at line 214, so the loop never sees `q == 1/2`. |
| src/square.rs:94:35 (`pc_equal_area_square`) | delete `-` | `normal_centred(c, h)` and `normal_centred(-c, h)` give the same bits: the series uses `c` only in even terms, and the erfc/erf branches mirror. |
| src/square.rs:95:35 | delete `-` | Same reason as line 94: the centred normal mass is even in its centre. |

The real code showed no defect.
