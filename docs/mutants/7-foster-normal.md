Mutants not caught before this row: 24; killed by this row: 0; listed as equivalent: 24.

# Mutants of foster, normal, square and gauss2 (row 7)

Source: cargo-mutants 27.1.0 at commit 0426ec90a9. Lines are those of that commit and of the head of this row.
This row did not run cargo-mutants again (the run was not allowed on this machine); each entry below was
checked against the code by reading, and the facts that it depends on are pinned by tests.

Tests that pin the facts: `tests/mutants_6_foster_normal.rs` (centred mass even in the centre, mirrored
miss, quantile at a quarter tail, principal axes of the zero matrix) and `tests/mutants_7_foster_normal.rs`
(`asin(1)` bits, `Float::max` with a NaN receiver, odd upper quantile, miss on the disk edge). In
`src/foster.rs`, `cached_chord_series_preserves_normal_mass_bits` and
`cached_chord_series_matches_normal_mass_on_a_dense_grid` check that `ChordSeries::mass` gives the bits of the
series branch of `normal::mass`.

## Equivalent

The rows at lines 155, 279 and 280 of `src/foster.rs` depend on one code fact: the cache and
`normal_centred` give the same bits whenever the series conditions are true, and `integrand` checks those
conditions again before it reads the cache; so a change that only selects the cache or `normal_centred`
gives the same result.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/foster.rs:127:41 (`ChordSeries::mass`) | `*` to `/` | With `h <= 1/8` and `abs(c) h <= 1` the sum is between 1 and about 1.18, so a term found between the limits `eps * sum` and `eps / sum` is below half an ulp of the sum, and the extra terms do not change the rounded sum. |
| src/foster.rs:155:40 (`Disk::integrand`) | `*` to `+` | `half + 8 <= 1` is false, so the point goes to `normal_centred`, which takes the same series branch. |
| src/foster.rs:155:40 | `*` to `/` | The cache exists only when `max_half * 8 <= 1`, and `half <= max_half`, so `half / 8 <= 1` and `half * 8 <= 1` are both true. |
| src/foster.rs:155:53 | `<=` to `>` | A false test sends the point to `normal_centred`, which gives the cache bits. |
| src/foster.rs:155:84 | `*` to `+` | Either outcome gives the cache bits, because a false test sends the point to `normal_centred`. |
| src/foster.rs:155:84 | `*` to `/` | Either outcome gives the cache bits, because a false test sends the point to `normal_centred`. |
| src/foster.rs:155:91 | `<=` to `>` | `abs(centre) * half <= max_half * abs(centre) <= 1` when the cache exists, so the point goes to `normal_centred`, which gives the cache bits. |
| src/foster.rs:177:31 (`Disk::break_points`) | `<` to `>` | The offsets {-8, -4, -2, -1, 0, 1, 2, 4, 8} are symmetric, so a reversed sign gives the same set of points, and the array is sorted. |
| src/foster.rs:179:33 | `<` to `<=` | At `x = 1` the new point `asin(1)` has the bits of the `pi/2` padding that it replaces (28 points at most fill 40 slots). |
| src/foster.rs:184:36 | `+` to `-` | `abs(zp) - k s2` over the symmetric offsets is the same set as `abs(zp) + k s2`, and the array is sorted. |
| src/foster.rs:278:24 (`pc_foster`) | delete `-` | The centre is used only in the chord mass, which is even in the centre in bits (even Hermite terms, mirrored erfc branches, odd `erf`), and `break_points` uses `abs(zp)`. |
| src/foster.rs:279:22 | `/` to `*` | `max_half` only chooses whether the cache exists, and the cache bits equal the `normal_centred` bits. |
| src/foster.rs:280:36 | `*` to `+` | The cache is not made, and `normal_centred` gives the same bits. |
| src/foster.rs:280:36 | `*` to `/` | More caches are made, but `integrand` reads one only when its own series conditions are true. |
| src/foster.rs:280:49 | `<=` to `>` | A cache made for a wide chord is read only where `integrand` finds the series conditions true, and it has the `normal_centred` bits. |
| src/foster.rs:280:59 | `&&` to `\|\|` | `integrand` checks the series conditions again before it reads the cache. |
| src/foster.rs:280:75 | `*` to `+` | Each outcome only chooses between the cache and `normal_centred`, and the two give the same bits. |
| src/foster.rs:280:75 | `*` to `/` | Each outcome only chooses between the cache and `normal_centred`, and the two give the same bits. |
| src/foster.rs:280:86 | `<=` to `>` | `integrand` checks `abs(centre) * half <= 1` again, so a cache that must not be used is not read. |
| src/gauss2.rs:79:34 (`principal_2d`) | `>` to `>=` | `var_major = 0` only when all inputs are 0, and then `Float::max` gives 0 for the NaN `0 / 0`. |
| src/normal.rs:218:25 (`normal_upper_quantile`) | `>` to `>=` | Only `tail = 1/4` sees the change, and the Halley steps from 0 and from `sqrt(-2 ln tail)` stop on the same bits (row 5 checked this by hand; `quantile_at_a_quarter_tail_has_the_fixture_bits` pins the value). |
| src/normal.rs:237:31 | `>` to `>=` | `q = 1/2` returns 0 at line 214, so the loop never sees `q == 1/2`. |
| src/square.rs:94:35 (`pc_equal_area_square`) | delete `-` | `normal_centred(c, h)` and `normal_centred(-c, h)` give the same bits: the series uses `c` only in even terms, and the erfc/erf branches mirror. |
| src/square.rs:95:35 | delete `-` | Same reason as line 94: the centred normal mass is even in its centre. |

The real code showed no defect.
