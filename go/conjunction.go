// Package conjunction provides conjunction geometry and collision probability.
// It ports the Rust crate ricemath-conjunction in this repository.
// Lengths use one unit L and times one unit t; speeds use L/t, variances L^2,
// and angles radians. Probabilities have no unit.
package conjunction

// Version is the version of the Rust crate this package ports.
const Version = "0.1.1"

// Float is a floating-point type supported by the public API.
type Float interface{ ~float32 | ~float64 }
