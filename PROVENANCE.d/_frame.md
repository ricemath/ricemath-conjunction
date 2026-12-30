# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S, including `mpmath.quad`, `mpmath.gammainc`, `mpmath.eigsy`, `mpmath.findroot`, `mpmath.polyroots`), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms, `numpy.linalg`) |
| scipy (`scipy.special.ndtr`, `scipy.integrate.quad`, `scipy.stats.ncx2`) | 1.18.1 | BSD-3-Clause | documentation | route X values of the normal mass, the disk integral and the Chan series; source not read |
| Foster, J. L. (1992), NASA report on the numerical integration of the 2-D probability of collision | as published | report (cite, no text copied) | text | named by the plan as the Foster method; not read (`read: none`), not on the machine of the seed session |
| Chan, F. K., Spacecraft Collision Probability (2008) | as published | book (cite, no text copied) | text | named by the plan as the Chan method; not read |
| Alfano, S. (2005), the maximum probability of collision over the covariance size | as published | paper (cite, no text copied) | text | named by the plan as the Alfano method; not read |
| Vallado, D. A., Fundamentals of Astrodynamics and Applications | as published | book (cite, no text copied) | text | the encounter frames and the three-dimensional distance; not read |
| Mahalanobis, P. C. (1936), On the generalized distance in statistics | as published | paper (cite, no text copied) | text | named by the work request for the three-dimensional distance; not read |
<!-- parts -->

The oracle packages live in a separate Python environment (owner approval 2026-11-30). The seed session
CALLED mpmath, numpy and scipy for values only; it did not READ their source to write the Rust code. The
Rust code is written new from the mathematical relations (the projection of linear relative motion on the
relative velocity, the cross-product frame, the eigenvalues of a symmetric 2 x 2 matrix, the Cholesky form
of the Mahalanobis distance, the bivariate normal density and its integral over a disk, the Poisson mixture
of the noncentral chi-square distribution, the conic radii at the apsides). No upstream code is ported. The
stable forms of the stub docs (for example `var_minor = det / var_major`, the midpoint Hermite series of the
normal mass, the centred form for a short side, the composite Gauss-Legendre rule with break points of the
Foster integral, the log form of the Chan terms) were derived in the seed session from these relations and
checked against the oracle.

No code of another conjunction or collision-probability tool was read or copied, and none was installed
where the fixtures were made. There is no independent conjunction tool among the validation routes of the
seed. A later row may add a comparison with published test cases when a session reads them; that row adds
the source as read in the table above first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

## Citations named in the README

The README names these sources. The column "Read" tells what the authors read. The value `none` means that no text of the source was read.

| Source | Named for | Read | Locator |
|---|---|---|---|
| J. L. Foster (1992), NASA report on numerical integration of two-dimensional collision probability | the Foster method | none | missing |
| F. K. Chan, Spacecraft Collision Probability (2008) | the Chan series | none | missing |
| S. Alfano (2005), maximum collision probability over covariance size | the small-radius maximum over scale | none | missing |
| D. A. Vallado, Fundamentals of Astrodynamics and Applications | encounter frames | none | missing |
| mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1 (BSD-3-Clause) | reference values for the tests | none (source code not read; called for values only) | not applicable |

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of another conjunction tool while writing this repository. Nothing was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
