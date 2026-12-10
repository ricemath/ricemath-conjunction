package conjunction

// Version is the version of the Rust crate this package ports.
const Version = "0.1.1"

// Float is a floating-point type supported by the public API.
type Float interface{ ~float32 | ~float64 }
