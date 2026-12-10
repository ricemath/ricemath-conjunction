# Changelog

This file follows the form of https://keepachangelog.com/en/1.1.0/.

Each release is the git tag `go/v<version>`.

## [0.1.1]

First Go release.

- Port of every public function of the Rust crate: closest approach, encounter and RTN frames, covariance rotation, encounter plane, principal axes, Mahalanobis distance, Pc methods (small radius, Foster, Chan, equal-area square, maximum and dilution), normal functions, apsis gap, and encounter and ellipsoid durations.
- Package `conjunction` uses the standard library only.
