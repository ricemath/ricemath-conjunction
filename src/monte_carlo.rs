//! Monte Carlo collision probability from caller-supplied standard normal draws.
//!
//! Derivation (no source text read): order the relative state as `(rx, ry, rz, vx, vy, vz)`.
//! A lower triangular factor `L` satisfies `C = L L^T`, so `m + L z` has mean `m` and
//! covariance `C` when the six components of `z` are independent standard normals.
//! Cholesky elimination uses `Lij = (Cij - sum_k Lik Ljk)/Ljj`; a zero pivot requires
//! a zero residual column and permits deterministic components. No jitter is added.
//! For each draw, minimize `|r + t v|^2` over all real `t`. If `v` is nonzero the
//! distance is `|r cross (v/|v|)|`; otherwise it is `|r|`. Count strictly `distance < r`.
//!
//! The hit indicators are independent Bernoulli trials only when the caller's draws are
//! independent. For a Bernoulli variable, the second derivative of its centred log moment
//! generating function is a tilted Bernoulli variance, at most `1/4`. Integrating twice
//! from zero gives `log E exp(s(X-p)) <= s^2/8`. Markov's inequality, minimized at
//! `s = 4 d`, bounds each sample-mean tail by `exp(-2 n d^2)`. The union bound gives
//! `d = sqrt(log(2/alpha)/(2 n))`, and `[max(0,p_hat-d), min(1,p_hat+d)]` has coverage
//! at least `1-alpha` in exact arithmetic. This conservative binomial confidence interval
//! is not a normal approximation and works with zero hits or all hits.
//!
//! Rare events need many samples: the relative standard error is
//! `sqrt((1-p)/(n p))`, so a desired relative standard error `q` needs about
//! `(1-p)/(p q^2)` draws. At `p=1e-6`, `q=0.1`, that is about 100 million.
//! This conservative interval needs `n >= log(2/alpha)/(2 d^2)` for absolute half width
//! `d`; resolving `1e-6` to 10% with `alpha=0.05` takes about 185 trillion draws.
//! Deterministic or correlated inputs reproduce counts but carry no coverage guarantee.

use crate::error::{check_positive, check_state, invalid, value};
use crate::vector::{cross, div, norm};
use crate::{Error, Float, State};

/// Monte Carlo counts and dimensionless probability bounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MonteCarlo<T> {
    /// Number of strict collisions.
    pub hits: usize,
    /// Number of six-component draws.
    pub samples: usize,
    /// Hit count divided by sample count.
    pub pc: T,
    /// Conservative two-sided binomial confidence bounds, inclusive, in `[0, 1]`.
    pub interval: [T; 2],
}

/// Counts hits in a list of possible close passes that you supply, and gives the fraction of hits
/// with a range for the chance of a hit. Use it to check the other `pc_` functions, or when the
/// uncertainty is not a simple 2-D bell curve.
///
/// Sample collision probability for straight relative motion over all real time.
///
/// # Usage
/// Give the mean relative `State` at a common epoch (`L`, `L/t`), a symmetric 6 by 6
/// covariance ordered `(rx,ry,rz,vx,vy,vz)`, positive combined radius `r` in `L`,
/// and a nonempty finite slice `normals` with six independent standard normals per draw.
/// The covariance blocks have units `L^2`, `L^2/t`, and `L^2/t^2`. It must admit
/// Cholesky elimination with nonnegative pivots in `T`; singular covariances are allowed
/// when a zero pivot has zero residuals. All entries and mean components must be finite.
/// `alpha` is the two-sided failure probability, strictly between zero and one; use
/// `1.0/20.0` for at least 95% coverage under independent normal sampling.
/// Each draw is used once, in order. The function has no RNG and allocates nothing.
/// Counts must fit the exact integer range of `T` (up to `2^24` for `f32`, `2^53` for `f64`).
/// See the module documentation for sample requirements and the interval derivation.
///
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// A nonsymmetric or indefinite covariance is invalid. [`Error::NoValue`] means a
/// factorization or sampled arithmetic result cannot be represented finitely.
/// Near-singular matrices can fail elimination due to rounding; no tolerance or jitter
/// silently changes the covariance. No partial counts are returned on failure.
///
/// # Examples
/// ```
/// use ricemath_conjunction::{State, monte_carlo::pc_monte_carlo};
/// let mean = State { r: [0.0_f64; 3], v: [0.0, 1.0, 0.0] };
/// let covariance = [[0.0; 6]; 6];
/// let draws = [0.0; 12]; // Illustrative deterministic draws, not a random experiment.
/// let result = pc_monte_carlo(mean, covariance, 1.0, &draws, 1.0 / 20.0)?;
/// assert_eq!(result.hits, 2);
/// // Choose a different confidence level through alpha:
/// let wider = pc_monte_carlo(mean, covariance, 1.0, &draws, 1.0 / 100.0)?;
/// assert!(wider.interval[0] <= result.interval[0]);
/// # Ok::<(), ricemath_conjunction::Error>(())
/// ```
///
/// # How it fits
///
/// Use [`crate::pc_foster`] for a fast answer from an `Encounter`; this function samples the full 6
/// x 6 state uncertainty instead. The range comes from a [binomial confidence
/// interval](https://en.wikipedia.org/wiki/Binomial_proportion_confidence_interval) and the draws
/// pass through a [Cholesky factor](https://en.wikipedia.org/wiki/Cholesky_decomposition). For each
/// draw it finds the miss as [`crate::closest_approach`] does. See also [Monte Carlo
/// method](https://en.wikipedia.org/wiki/Monte_Carlo_method).
///
/// # See also
/// [`crate::pc_foster`], [`crate::closest_approach`].
///
/// # References
///
/// Method: `docs/methods/monte_carlo.md#pc_monte_carlo`.
/// No outside source is named for this method.
pub fn pc_monte_carlo<T: Float>(
    relative: State<T>,
    covariance: [[T; 6]; 6],
    r: T,
    normals: &[T],
    alpha: T,
) -> Result<MonteCarlo<T>, Error> {
    check_state("relative", &relative)?;
    let factor = factor_covariance(&covariance)?;
    check_positive("r", r)?;
    let samples = normals.len() / 6;
    if samples == 0
        || normals.len() % 6 != 0
        || normals.iter().any(|z| !z.is_finite())
        || usize::checked_shl(1, T::MANTISSA_DIGITS).is_some_and(|limit| samples > limit)
    {
        return Err(invalid(
            "normals",
            "finite six-component draws with an exactly representable nonzero count required",
        ));
    }
    if !(alpha.is_finite() && alpha > T::ZERO && alpha < T::ONE) {
        return Err(invalid(
            "alpha",
            "must be finite and strictly between zero and one",
        ));
    }
    let mut hits = 0;
    for draw in normals.chunks_exact(6) {
        let [rx, ry, rz] = relative.r;
        let [vx, vy, vz] = relative.v;
        let mut sample = [rx, ry, rz, vx, vy, vz];
        for (component, row) in sample.iter_mut().zip(factor) {
            for (coefficient, z) in row.iter().zip(draw) {
                *component = value(*component + *coefficient * *z)?;
            }
        }
        let [rx, ry, rz, vx, vy, vz] = sample;
        let position = [rx, ry, rz];
        let velocity = [vx, vy, vz];
        let scale = vx.abs().max(vy.abs()).max(vz.abs());
        let distance = if scale == T::ZERO {
            value(norm(position))?
        } else {
            let scaled = div(velocity, scale);
            value(norm(cross(position, div(scaled, norm(scaled)))))?
        };
        if distance < r {
            hits += 1;
        }
    }
    let count = integer::<T>(samples);
    let pc = integer::<T>(hits) / count;
    // ln(2)-ln(alpha) avoids overflow for subnormal alpha.
    let width = ((T::TWO.ln() - alpha.ln()) / count * T::HALF).sqrt();
    Ok(MonteCarlo {
        hits,
        samples,
        pc,
        interval: [(pc - width).max(T::ZERO), (pc + width).min(T::ONE)],
    })
}

/// Convert a count by base-256 digits, without casts or allocation.
fn integer<T: Float>(n: usize) -> T {
    n.to_be_bytes().iter().fold(T::ZERO, |sum, digit| {
        sum * T::from(256) + T::from(u16::from(*digit))
    })
}

/// Cholesky elimination, allowing exact zero residual columns for semidefinite inputs.
fn factor_covariance<T: Float>(covariance: &[[T; 6]; 6]) -> Result<[[T; 6]; 6], Error> {
    let bad = || {
        invalid(
            "covariance",
            "must be finite, symmetric and positive semidefinite",
        )
    };
    for (i, row) in covariance.iter().enumerate() {
        for (j, entry) in row.iter().enumerate() {
            if !entry.is_finite() || covariance.get(j).and_then(|r| r.get(i)) != Some(entry) {
                return Err(bad());
            }
        }
    }
    let mut lower = [[T::ZERO; 6]; 6];
    for (i, row) in covariance.iter().enumerate() {
        let mut current = [T::ZERO; 6];
        for (j, entry) in row.iter().enumerate().take(i + 1) {
            let previous = if i == j {
                current
            } else {
                *lower.get(j).ok_or_else(bad)?
            };
            let residual = value(
                current
                    .iter()
                    .zip(previous)
                    .take(j)
                    .fold(*entry, |residual, (a, b)| residual - *a * b),
            )?;
            let coefficient = if i == j {
                if residual < T::ZERO {
                    return Err(bad());
                }
                residual.sqrt()
            } else {
                let pivot = *previous.get(j).ok_or_else(bad)?;
                if pivot == T::ZERO {
                    if residual != T::ZERO {
                        return Err(bad());
                    }
                    T::ZERO
                } else {
                    value(residual / pivot)?
                }
            };
            *current.get_mut(j).ok_or_else(bad)? = coefficient;
        }
        *lower.get_mut(i).ok_or_else(bad)? = current;
    }
    Ok(lower)
}

#[rustfmt::skip]
#[path = "generated/monte_carlo.rs"]
mod forms;
pub use forms::*;
