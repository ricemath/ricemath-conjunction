// Package conjunctioncgo calls the Rust conjunction library through its C ABI.
// It requires cgo, a C compiler, and target/release/libricemath_conjunction_capi.a
// built with cargo build --release -p ricemath-conjunction-capi.
// The pure Go conjunction package is the default and supplies the State, Cov3,
// Approach, Frame, Encounter, Principal2, PcMax, and error types used here.
// Functions use float64; names ending in F32 use float32.
//
// The C ABI covers 17 computing functions in each precision. The following
// functions remain available only in pure Go: EncounterPlaneRtn, RelativeStateRtn,
// MissVectorRtn, PcOrientationBounds, PcMaxMajorAxis, PcMaxOrientationScale,
// PcSmallRadiusScaled, PcDilutionScales, NormalUpperTail, NormalUpperQuantile,
// NormalQuantile, EllipsoidEntryExit, and EllipsoidDuration.
// With CGO_ENABLED=0 only this package documentation is built.
package conjunctioncgo
