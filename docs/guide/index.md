# Choose a spacecraft conjunction calculation

Find Rust guides for spacecraft closest approach, encounter-plane covariance, collision probability (Pc), Gaussian interval mass, and orbit screening, with consistent length and time units and dimensionless probabilities.
Each guide gives a runnable public-API example, valid inputs, errors, and fixture-based validation limits.
The groups below follow [README: What you can compute](../../README.md#what-you-can-compute).

## Find closest approach and project the encounter plane

- [Find closest approach and project the encounter plane](closest-approach-and-encounter-plane.md): Compute TCA, miss distance, relative speed, frame axes, and combined position covariance from two states.

## Compute collision probability with Foster, Chan, or an equal-area square

- [Compute collision probability with Foster, Chan, or an equal-area square](collision-probability-foster-chan-square.md): Choose a disk integral or an approximate isotropic or square model for encounter-plane Pc.

## Find covariance principal axes and Mahalanobis distance

- [Find covariance principal axes and Mahalanobis distance](covariance-principal-axes-and-mahalanobis-distance.md): Inspect ellipse variances and orientation, then measure the miss in standard deviations.

## Compute standard normal interval probability

- [Compute standard normal interval probability](normal-interval-probability.md): Integrate Gaussian mass using bounds or a centre and half width in standard-deviation coordinates.

## Maximize small-radius collision probability over covariance scale

- [Maximize small-radius collision probability over covariance scale](maximum-small-radius-collision-probability.md): Compute the maximum after Alfano and the standard-deviation scale where it occurs.

## Screen orbit radial gaps and encounter duration

- [Screen orbit radial gaps and encounter duration](orbit-screening-and-encounter-duration.md): Check apsis overlap for elliptic orbits and compute time inside a screening sphere.

## Use numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): Give each input a value and a standard deviation, and read the standard deviation of the result, a warning or an unavailable output.

## Which function do I need?

| Question or search terms | Public function(s) | Guide |
|---|---|---|
| When is time of closest approach, TCA, or minimum separation? What is relative speed? | `closest_approach` | [Closest approach](closest-approach-and-encounter-plane.md) |
| How do I build an encounter frame with axes normal to relative velocity and project position covariance? | `encounter_frame`, `encounter_plane` | [Encounter plane](closest-approach-and-encounter-plane.md) |
| How do I integrate collision probability, Pc, over a hard-body disk with Foster's method? | `pc_foster` | [Disk Pc](collision-probability-foster-chan-square.md) |
| How do I use Chan's series or an equal-area square estimate? | `pc_chan`, `pc_equal_area_square` | [Approximate Pc models](collision-probability-foster-chan-square.md) |
| What are the covariance ellipse principal axes, eigenvalues, and orientation? | `principal_2d` | [Covariance axes](covariance-principal-axes-and-mahalanobis-distance.md) |
| What is the Mahalanobis distance or miss distance in sigma units? | `mahalanobis_2d` | [Standardized miss distance](covariance-principal-axes-and-mahalanobis-distance.md) |
| How do I find Gaussian mass, standard normal interval probability, or a CDF difference? | `normal_interval`, `normal_centred` | [Normal interval mass](normal-interval-probability.md) |
| How do I evaluate density times disk area for a small hard-body radius? | `pc_small_radius` | [Small-radius Pc](maximum-small-radius-collision-probability.md) |
| What is maximum Pc after Alfano over covariance size? Does k scale variance or standard deviation? | `pc_max_small_radius` | [Covariance-scale maximum](maximum-small-radius-collision-probability.md) |
| Can I exclude disjoint radial shells using periapsis/perigee and apoapsis/apogee? | `apsis_gap` | [Apsis filter](orbit-screening-and-encounter-duration.md) |
| How long is a straight encounter inside a screening sphere or conjunction window? | `encounter_duration` | [Encounter duration](orbit-screening-and-encounter-duration.md) |

Use the frame convention in the encounter-plane guide when interpreting axes.
Inputs use one length unit `L`, time unit `t`, speeds `L/t`, covariances `L²`, and angles in radians; Pc and standardized normal coordinates are dimensionless.
The crate uses caller-supplied states and covariances and linear relative motion; it does not propagate orbits.
See the [root function index](../../README.md#find-a-function-by-its-inputs-and-result), [specifications](../../spec/), and [validation report](../validation-report.json) for API details and measured cases.
