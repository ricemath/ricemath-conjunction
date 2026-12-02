// Package conjunctioncgo exposes Rust's 17 C computing functions in float64 and F32.
// It needs cgo, a C compiler, and target/release/libricemath_conjunction_capi.a
// (cargo build --release -p ricemath-conjunction-capi). The default pure Go package
// supplies State, Cov3, Approach, Frame, Encounter, Principal2, PcMax and error types.
// Pure Go only: EncounterPlaneRtn, RelativeStateRtn, MissVectorRtn,
// PcOrientationBounds, PcMaxMajorAxis, PcMaxOrientationScale, PcSmallRadiusScaled,
// PcDilutionScales, NormalUpperTail, NormalUpperQuantile, NormalQuantile,
// EllipsoidEntryExit, EllipsoidDuration. With CGO_ENABLED=0 only this doc is built.
package conjunctioncgo
