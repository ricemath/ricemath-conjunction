// Package conjunction calculates conjunction geometry and collision
// probability for two space objects.
//
// It is a port of the Rust crate ricemath-conjunction in the same repository.
// It uses pure Go and the standard library only. It needs no cgo and no other
// module.
//
// Lengths use one unit L and times use one unit t. Speeds use L/t, variances
// use L^2 and angles use radians. Probabilities have no unit.
//
// # Types
//
// The functions are generic over [Float]. Its type set is ~float32 | ~float64.
// The numeric structs are [State], [Cov3], [Approach], [Frame], [Encounter],
// [Principal2] and [PcMax]. They take a type parameter T that is a [Float].
// Plain structs perform no validation on assignment.
//
// # Errors
//
// A computing function returns a result and an error. Check the error before
// you use the result. Use errors.Is with [ErrInvalidInput], [ErrNoValue] or
// [ErrNoConvergence] to test a category. Use errors.As with [InvalidInputError],
// [NoValueError] or [NoConvergenceError] to read the details.
//
// # Examples
//
// See the examples in the documentation of [Principal2d] and of the other
// functions. The example files of this package are executable and checked by
// go test.
package conjunction
