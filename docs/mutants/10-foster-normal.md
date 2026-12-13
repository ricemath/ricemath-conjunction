Mutants not caught before this row: 22; killed by this row: 0; listed as equivalent: 22.

# Mutants of foster, normal, square and gauss2 (row 10)

cargo-mutants 27.1.0 was not run in this row (the run command was not allowed on this machine). Each entry
was checked by reading the code and by the tests named below; the real code showed no defect. The facts are
pinned by `tests/mutants_10_foster_normal.rs` and by `cached_chord_series_preserves_normal_mass_bits` in
`src/foster.rs`.

Foster rows 155, 278, 279 and 280 depend on one fact: `ChordSeries::mass` and `normal_centred` use the same
operations in the same order, so they give the same bits whenever the series conditions hold, and
`Disk::integrand` tests those conditions again before it reads the cache. A change that only selects the cache
or `normal_centred`, or only decides whether the cache exists, gives the same result.

| Location | Mutation | Why it is equivalent |
| --- | --- | --- |
| src/foster.rs:155:40 (`Disk::integrand`) | `*` to `+` | `half + 8 <= 1` is false, so the point goes to `normal_centred`, which takes the same series branch. |
| src/foster.rs:155:40 | `*` to `/` | The cache exists only when `max_half * 8 <= 1` and `half <= max_half`, so `half / 8 <= 1` and `half * 8 <= 1` are both true. |
| src/foster.rs:155:53 | `<=` to `>` | A false test sends the point to `normal_centred`, which gives the cache bits. |
| src/foster.rs:155:84 | `*` to `+` | A false test sends the point to `normal_centred`, which gives the cache bits. |
| src/foster.rs:155:84 | `*` to `/` | A false test sends the point to `normal_centred`, which gives the cache bits. |
| src/foster.rs:155:91 | `<=` to `>` | A false test sends the point to `normal_centred`, which gives the cache bits. |
| src/foster.rs:179 (`Disk::break_points`) | `<` to `<=` | Only `j = 0` changes, and `-0 * s1` added to `xp` or `zp` gives the same bits. |
| src/foster.rs:184 | `+` to `-` | The offsets `j` and `-j` are both in the list, so the same set of points is made and then sorted. |
| src/foster.rs:278 (`pc_foster`) | delete `-` | The centred mass is exactly even in its centre (the series uses `c * c` and an even Hermite recurrence). |
| src/foster.rs:279 | `/` to `*` | `max_half` only decides if the cache exists, and the cache gives the bits of `normal_centred`. |
| src/foster.rs:280:36 | `*` to `+` | `max_half + 8 <= 1` is false, so there is no cache and `normal_centred` gives the same bits. |
| src/foster.rs:280:36 | `*` to `/` | A cache that exists for a larger `max_half` is only read when `integrand` tests the series conditions again. |
| src/foster.rs:280:49 | `<=` to `>` | The cache is absent or unused, and `normal_centred` gives the same bits. |
| src/foster.rs:280:59 | `&&` to `\|\|` | A cache made with a wrong test is only read when `integrand` tests the series conditions again. |
| src/foster.rs:280:75 | `*` to `+` | The cache is absent or unused, and `normal_centred` gives the same bits. |
| src/foster.rs:280:75 | `*` to `/` | A cache made with a wrong test is only read when `integrand` tests the series conditions again. |
| src/foster.rs:280:86 | `<=` to `>` | The cache is absent or unused, and `normal_centred` gives the same bits. |
| src/gauss2.rs:79 (`principal_2d`) | `>` to `>=` | `var_major` is zero only when both diagonal terms and `sxy` give zero, so the quotient is `0 / 0`, and `Float::max` returns `0` for a NaN left side. |
| src/normal.rs:218 (`normal_upper_quantile`) | `>` to `>=` | Only `tail = 1/4` changes the start point, and the Halley steps then reach the same bits (`quantile_at_a_quarter_tail_has_the_fixture_bits`). |
| src/normal.rs:237 | `>` to `>=` | `q == 1/2` returns zero before this line, so the tie is never reached. |
| src/square.rs:94 (`pc_equal_area_square`) | delete `-` | The centred mass has the same bits for `c` and `-c`: the bounds are mirrored and `erf` and `erfc` are odd. |
| src/square.rs:95 | delete `-` | The centred mass has the same bits for `c` and `-c`: the bounds are mirrored and `erf` and `erfc` are odd. |
