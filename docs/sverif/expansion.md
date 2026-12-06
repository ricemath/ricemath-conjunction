# Expansion after release 0.1

This is a proposed scope, not an amendment to PLAN.md or an implementation authorization.
Basis: PLAN.md (scope, adjustments 1–5, C1–C14, later list), all 15 spec inventories,
PROVENANCE.md, src/lib.rs public re-exports, and docs/sverif/dod.md (D1, D5, D7).
The base already specifies 30 mathematical functions: RTN conversions/relative states,
ellipsoid crossings, normal tails/quantiles, dilution scales and small-radius shape maxima
are present extensions, not new candidates. Root re-exports alone list only the original set.

SKIPPED: pinned upstream documentation, neighboring module names/docstrings, upstream
licence texts and published papers were unavailable in the permitted repository inputs.
This session prohibits network, so no download was attempted. No claim of upstream module
coverage, independently checked upstream licence, or published-case agreement is made.
Source labels below mean repository evidence or an unread topic lead, never upstream code.
The ASTRO-6 catalog description is supplied context; the catalog itself is unavailable.

Source/licence key (every table row references a key):

- **R**: repository mathematical definitions in the named spec/PLAN topic; new derivation,
  intended MIT OR Apache-2.0 under the existing owner rules; no external code or data.
- **V**: Vallado book, as published, listed in PROVENANCE.md; unread, locator missing;
  book citation only, no copying permission asserted. A later read must check edition/terms.
- **F**: Foster report (1992), as published, listed in PROVENANCE.md; unread, locator missing;
  report citation only, no redistribution terms verified.
- **C**: Chan book (2008), as published, listed in PROVENANCE.md; unread, locator missing;
  book citation only, no copying permission asserted.
- **O/X**: reference software mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1,
  BSD-3-Clause according to PROVENANCE.md, not a fresh licence audit. Documentation only;
  call packages for values, never inspect/port source. X uses only the permitted documented
  areas: numpy.linalg, scipy.special.ndtr, scipy.integrate.quad and scipy.stats.ncx2.
  Numerical inversion in X can use independently written bisection around quad; no new
  scipy optimizer or random-module source is needed. No external data is used by the drafts.

Signatures are Rust sketches: `T: Float`, `State`, `Cov3`, `Encounter`, `Error` are existing
crate types; sketches omit `pub` and the generic bound to keep the table readable.
PLAN C2 units apply: one length L and time t, covariance L^2, speed L/t,
angles in radians and probabilities/correlation dimensionless. Inputs share an epoch/frame.
Each core estimate counts medium rows including spec, independent oracle/generator work,
generated fixtures and tests: normally one generator row plus one implementation row.
A trivial adapter can share a generator row with other adapters, hence **1–2m**.
Each row must fit 40 minutes of model writing plus separate test work; research is a separate
bounded row. A binding bundle **B = +5–6m**: C/header/error details +1m, wasm/JS +1m,
pure Go +1m, ctypes +1m, pyo3 +1m; cgo +0–1m if separately needed. These are additions
per independently delivered API group, not a claim that bindings already exist. Shared
bindings can reduce total rows only after scope is agreed. Other surfaces need separate
owner sizing if added to the done bar. Tests must remain under one minute each.

| ID / kind | Name and Rust signature sketch | User reason and repository/topic source | Source / licence | Oracle route | Size | Needs / ownership |
|---|---|---|---|---|---|---|
| E1 Convenience | `encounter_from_sigmas(xm:T, zm:T, sx:T, sz:T, rho:T) -> Result<Encounter<T>,Error>` | Callers with standard deviations and correlation avoid assembling covariance fields; input-form use derived from spec/gauss2.yaml. | R; O/X | O covariance products at 60 digits; X numpy determinant/solve; P covariance reconstruction and unit scaling. | 1–2m + B | No new tools/dependency; decide representability errors and argument order; ASTRO-6. |
| E2 Convenience | `sphere_entry_exit(dr:[T;3], dv:[T;3], radius:T) -> Result<[T;2],Error>` | Screening users need signed entry/exit epochs rather than duration alone; spec/screen.yaml and spec/ellipsoid.yaml. | R, V; O/X | O quadratic roots; S polyroots; X numpy.roots; P equal-axis ellipsoid reduction and time shift. | 1–2m + B | Existing screen module; no new checker; retain past crossings/tangency conventions; ASTRO-6. |
| E3 Convenience | `pc_foster_batch(e:&[Encounter<T>], r:&[T], out:&mut [Result<T,Error>]) -> Result<(),Error>` | Callers screening many independent encounters can supply output storage; repeated spec/foster.yaml calls are the use source, with demand unmeasured. | R, F; O/X | O/S independent per-element disk integrals; X quad; P scalar parity, permutation and error isolation. | 2m + B | No allocation/SIMD/threading; agree slice-length and per-item error ABI, including pyo3; ASTRO-6. |
| E4 Convenience | `pc_foster_states(s1:State<T>, s2:State<T>, c1:Cov3<T>, c2:Cov3<T>, r:T) -> Result<T,Error>` | Users holding inertial states/covariances avoid manually composing projection and disk Pc; spec/encounter.yaml then spec/foster.yaml. | R, V, F; O/X | O direct 3-D covariance projection and disk integral; S conditional form; X numpy projection plus quad; P swap/rigid-motion/unit invariance. | 1–2m + B | Owner must authorize integration scope: ordinary function rows cannot call another function-row module; no new dependency/tool; ASTRO-6. |
| E5 Convenience | `pc_foster_radius(e:Encounter<T>, p:T) -> Result<T,Error>` | A caller with a target Pc obtains a disk radius without designing an inverse; inverse-input use of spec/foster.yaml. | R, F; O/X | O bracketed high-precision inversion of disk quadrature; S conditional integral; X independent bisection/quad; P round trip and monotonicity. | 2m + B, plus 1m feasibility if tails unresolved | Specify tail/plateau failure and stopping budget before coding; no new tool/dependency; ASTRO-6. |
| E6 Sibling | `pc_gaussian_sphere(mean:[T;3], c:Cov3<T>, r:T) -> Result<T,Error>` | A static 3-D uncertainty snapshot avoids projecting away one coordinate; PLAN adjustment 2 excludes 3-D Pc because 0.1 uses the 2-D short-encounter model. | R, C (topic lead); O/X | Proposed O/S independent volume/conditional quadratures; X nested quad; P rotations and isotropic central limit. | 1m research then at least 2 groups of 2m + B | Exclusion still holds; define static probability versus encounter event, full PSD checks and convergence research; ASTRO-6 only after scope decision. |
| E7 Sibling | `pc_long_encounter(s:RelativeTrajectory<T>, c:CovarianceHistory<T>, r:T, interval:[T;2]) -> Result<T,Error>` | Slow/curved encounters need an event probability across time; PLAN adjustment 2 defers long encounters in favor of a short-encounter model. | R, C (topic lead); O/X | O/X routes not yet defined: require a joint stochastic trajectory, not integration of instantaneous Pc; P short-encounter limit after model selection. | 1m model research, then rescope multiple m rows + B | Exclusion still holds; sketched history types do not exist; no invented temporal independence; ASTRO-6 research only, not implementation-ready. |
| E8 Sibling | `pc_monte_carlo_hits(samples:&[[T;2]], r:T) -> Result<u64,Error>` | An independent sampled disk hit count can validate quadrature; PLAN adjustment 2 explicitly excludes Monte Carlo. | R, F (disk region only); O/X | O exact generated classifications; X independent float64 classifications; P permutation/count bounds; statistical confidence is separate from numerical error. | 1m protocol research then 1–2m + B | Exclusion still holds; sample generation, random source and confidence method unresolved; no RNG dependency allowed; ASTRO-6 validation tool preferred, not Pc API. |
| E9 Sibling | `pc_foster_max_scale(e:Encounter<T>, r:T, k_bounds:[T;2]) -> Result<PcMax<T>,Error>` | Users needing a finite-disk scale maximum avoid applying the small-radius maximum outside its regime; PLAN adjustment 4 and spec/pc_shape.yaml. | R, F; O/X | Proposed O/S global interval search with independent quadratures; X quad scans only a coarse check; P bounds over sampled scales. | 1m global-optimum research then at least 2m + B | PLAN's general shape/orientation deferral is partly superseded by pc_shape; exact-disk optimization remains new. Need global guarantee and endpoint semantics; ASTRO-6. |
| E10 Adjacent | `propagate_tle(tle:&Tle, epoch:T) -> Result<State<T>,Error>` | Callers starting with catalog elements need states before conjunction geometry; PLAN adjustment 1 defers TLE/SGP4 propagation. | V topic lead, R; O/X documentation only | O/X algorithm-specific routes SKIPPED until propagation specification and independent permitted reference are approved; P epoch/units checks insufficient alone. | 1m source/scope research then continuation groups; B extra | Exclusion still holds. Owner: propagation catalog crate, outside ASTRO-6; shelf id unavailable. Tle type/new parser, epoch/time scales and element validity required; live TLE feed terms need owner check. |
| E11 Adjacent | `closest_approach_orbits(a:&Ephemeris<T>, b:&Ephemeris<T>, window:[T;2]) -> Result<Approach<T>,Error>` | Users of ephemerides need encounter candidates before the local linear model; PLAN adjustment 1 excludes orbital closest-approach search. | V topic lead, R; O/X | Proposed O high-precision stationary-point enumeration on synthetic polynomials; X independent roots/minima; P linear reduction and multiple-minimum tests. | 1m interpolation/search research then multiple 2m groups + B | Exclusion still holds. Owner: orbit propagation/search catalog crate outside ASTRO-6, id unavailable; agree global search, interpolation, ties and epochs. Ephemeris data terms need owner check. |
| E12 Adjacent | `propagate_position_covariance(phi:[[T;6];3], c:Cov6<T>) -> Result<Cov3<T>,Error>` | Callers with epoch state uncertainty need position covariance at encounter time; prerequisite gap in PLAN's caller-supplied covariance boundary. | R, V topic lead; O/X | O matrix congruence at 60 digits; X numpy matrix multiplication; P symmetry, PSD and identity selector. | 1m type/scope design then 2m + B | Owner: orbit uncertainty/propagation catalog crate outside ASTRO-6, id unavailable; Cov6 and transition matrix supplied, no dynamics here; no cross-crate dependency without approval. |

The adjacent ownership labels are topic assignments for owner confirmation, not invented catalog
identifiers. No catalog lookup, full-board read or external task creation was performed.
Python/other-language packaging, published-case comparisons and platform matrices in PLAN's
later list are delivery/validation work, not additional numerical candidates; D5/D7 of the
existing done bar cover present surfaces. Shape maxima are not re-proposed as absent functions.

Implementation handoff: the five linked drafts preserve the spec/ top-level fields and use
`status: proposed`; fixture paths and test names are future targets, not existing evidence.
Generator work must be separately authorized because ordinary function rows cannot edit tools,
fixtures or tests/common. Generate f32/f64 inputs independently, O/S at 60 digits and X in
float64, condition scales from O, all component/argument error cases, and MANIFEST updates;
never hand-enter reference values. Agree measured tolerance factors before implementation;
X must not weaken O. No draft adds dependencies, allocation, unsafe, new lint exceptions or
changes to the Petri net. New tests must run under one minute; no whole-board reads.

Proposed acceptance scenarios for later rows (not tests run by this document row):

- Given sigma/rho inputs, when converted, then covariance reconstructs and invalid fields follow argument order: `tests/encounter_from_sigmas.rs::covariance_and_errors` (E1).
- Given sphere paths including tangency/past crossings, when solved, then ordered times satisfy the boundary or return NoValue: `tests/sphere_entry_exit.rs::crossings_and_errors` (E2).
- Given mixed valid/invalid batches, when evaluated, then each item matches independent O and mismatch leaves output untouched: `tests/pc_foster_batch.rs::batch_contract` (E3).
- Given inertial states/covariances, when composed, then Pc matches independent projected quadrature and errors follow argument order: `tests/pc_foster_states.rs::states_and_errors` (E4).
- Given target probabilities in (0,1), when inverted, then radius increases with target and replays target within agreed conditioned bounds or reports an explicit failure: `tests/pc_foster_radius.rs::inverse_and_errors` (E5).

Ranked candidates, best use/size first; each line names the decision before work starts:

1. E1 [encounter_from_sigmas](proposed/encounter_from_sigmas.yaml): approve field/error convention and generator tolerance measurement.
2. E2 [sphere_entry_exit](proposed/sphere_entry_exit.yaml): approve signed-time adapter and nonrepresentable-root handling.
3. E4 [pc_foster_states](proposed/pc_foster_states.yaml): authorize cross-module composition and complete argument-order validation.
4. E3 [pc_foster_batch](proposed/pc_foster_batch.yaml): approve output/error ABI and B sizing; confirm callers need batching.
5. E5 [pc_foster_radius](proposed/pc_foster_radius.yaml): establish inverse accuracy/budget and tail feasibility before the implementation row.
6. E12 covariance propagation: confirm catalog owner and Cov6/transition contract without a new conjunction dependency.
7. E11 orbital closest approach: confirm external crate owner, interpolation and global minimum semantics.
8. E9 exact disk scale maximum: decide finite interval/global proof and whether it belongs in ASTRO-6.
9. E6 static 3-D sphere mass: decide static versus event semantics and accept the release-scope extension.
10. E10 TLE propagation: confirm propagation crate id, approved algorithm sources and input data terms.
11. E8 Monte Carlo: choose validation-only ownership and sample/confidence protocol without a library RNG.
12. E7 long encounter: approve a joint stochastic model and research scope before any API design.
