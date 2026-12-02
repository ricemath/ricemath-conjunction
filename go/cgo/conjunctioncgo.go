//go:build cgo

package conjunctioncgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm
#include "ricemath_conjunction.h"
// Each trampoline reads a numeric-only aggregate with the C ABI layout.
#define BRIDGES(S, T) \
int32_t call_closest_approach##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s1; rm_conjunction_state##S s2; } *a = in; return rm_conjunction_closest_approach##S(&a->s1, &a->s2, out, d); } \
int32_t call_encounter_frame##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s1; rm_conjunction_state##S s2; } *a = in; return rm_conjunction_encounter_frame##S(&a->s1, &a->s2, out, d); } \
int32_t call_rtn_frame##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s; } *a = in; return rm_conjunction_rtn_frame##S(&a->s, out, d); } \
int32_t call_cov_rtn_to_inertial##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s; rm_conjunction_cov3##S c; } *a = in; return rm_conjunction_cov_rtn_to_inertial##S(&a->s, &a->c, out, d); } \
int32_t call_cov_inertial_to_rtn##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s; rm_conjunction_cov3##S c; } *a = in; return rm_conjunction_cov_inertial_to_rtn##S(&a->s, &a->c, out, d); } \
int32_t call_encounter_plane##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s1; rm_conjunction_state##S s2; rm_conjunction_cov3##S c1; rm_conjunction_cov3##S c2; } *a = in; return rm_conjunction_encounter_plane##S(&a->s1, &a->s2, &a->c1, &a->c2, out, d); } \
int32_t call_principal_2d##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T sxx; T sxy; T syy; } *a = in; return rm_conjunction_principal_2d##S(a->sxx, a->sxy, a->syy, out, d); } \
int32_t call_mahalanobis_2d##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; } *a = in; return rm_conjunction_mahalanobis_2d##S(&a->e, out, d); } \
int32_t call_pc_small_radius##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_small_radius##S(&a->e, a->r, out, d); } \
int32_t call_pc_foster##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_foster##S(&a->e, a->r, out, d); } \
int32_t call_pc_chan##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_chan##S(&a->e, a->r, out, d); } \
int32_t call_pc_equal_area_square##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_equal_area_square##S(&a->e, a->r, out, d); } \
int32_t call_pc_max_small_radius##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_max_small_radius##S(&a->e, a->r, out, d); } \
int32_t call_normal_interval##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T lo; T hi; } *a = in; return rm_conjunction_normal_interval##S(a->lo, a->hi, out, d); } \
int32_t call_normal_centred##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T centre; T half; } *a = in; return rm_conjunction_normal_centred##S(a->centre, a->half, out, d); } \
int32_t call_apsis_gap##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T a1; T e1; T a2; T e2; } *a = in; return rm_conjunction_apsis_gap##S(a->a1, a->e1, a->a2, a->e2, out, d); } \
int32_t call_encounter_duration##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T miss; T speed; T d; } *a = in; return rm_conjunction_encounter_duration##S(a->miss, a->speed, a->d, out, d); }
BRIDGES(, double)
BRIDGES(_f32, float)
typedef int32_t (*bridge)(void *, void *, rm_conjunction_error_detail *);
static int32_t dispatch(void *fn, void *in, void *out, rm_conjunction_error_detail *d) { return ((bridge)fn)(in, out, d); }
*/
import "C"

import (
	"fmt"
	"unsafe"

	conjunction "github.com/ricemath/ricemath-conjunction-rust/go"
)

type pair[A, B any] struct {
	A A
	B B
}

// invoke is the only unsafe boundary. Its private callers use numeric structs
// whose field order, widths, and alignment match the corresponding C aggregates.
// C reads inputs and writes output and detail synchronously; it retains no pointers.
func invoke[O, I any](fn unsafe.Pointer, in I) (out O, err error) {
	var detail C.rm_conjunction_error_detail
	input, output := unsafe.Pointer(&in), unsafe.Pointer(&out)
	code := C.dispatch(fn, input, output, &detail)
	if code == 0 {
		return out, nil
	}
	field, reason := C.GoString(&detail.field[0]), C.GoString(&detail.reason[0])
	switch code & 255 {
	case C.RM_CONJUNCTION_INVALID_INPUT:
		err = &conjunction.InvalidInputError{Name: field, Reason: reason}
	case C.RM_CONJUNCTION_NO_VALUE:
		err = &conjunction.NoValueError{Reason: reason}
	case C.RM_CONJUNCTION_NO_CONVERGENCE:
		err = &conjunction.NoConvergenceError{Reason: reason}
	default:
		err = fmt.Errorf("conjunction C status %d: %s", int32(code), reason)
	}
	return out, err
}

// Factories bind the C entry point while preserving each public Go signature.
func unary[I, O any](fn unsafe.Pointer) func(I) (O, error) {
	return func(a I) (O, error) { return invoke[O](fn, a) }
}

func binary[A, B, O any](fn unsafe.Pointer) func(A, B) (O, error) {
	return func(a A, b B) (O, error) { return invoke[O](fn, pair[A, B]{a, b}) }
}

func ternary[T, O any](fn unsafe.Pointer) func(T, T, T) (O, error) {
	return func(a, b, c T) (O, error) { return invoke[O](fn, [3]T{a, b, c}) }
}

func quaternary[A, B, O any](fn unsafe.Pointer) func(A, A, B, B) (O, error) {
	return func(a, b A, c, d B) (O, error) { return invoke[O](fn, pair[[2]A, [2]B]{[2]A{a, b}, [2]B{c, d}}) }
}

var (
	// ClosestApproach calls the corresponding Rust function through the C ABI.
	ClosestApproach = binary[conjunction.State[float64], conjunction.State[float64], conjunction.Approach[float64]](C.call_closest_approach)
	// EncounterFrame calls the corresponding Rust function through the C ABI.
	EncounterFrame = binary[conjunction.State[float64], conjunction.State[float64], conjunction.Frame[float64]](C.call_encounter_frame)
	// RtnFrame calls the corresponding Rust function through the C ABI.
	RtnFrame = unary[conjunction.State[float64], conjunction.Frame[float64]](C.call_rtn_frame)
	// CovRtnToInertial calls the corresponding Rust function through the C ABI.
	CovRtnToInertial = binary[conjunction.State[float64], conjunction.Cov3[float64], conjunction.Cov3[float64]](C.call_cov_rtn_to_inertial)
	// CovInertialToRtn calls the corresponding Rust function through the C ABI.
	CovInertialToRtn = binary[conjunction.State[float64], conjunction.Cov3[float64], conjunction.Cov3[float64]](C.call_cov_inertial_to_rtn)
	// EncounterPlane calls the corresponding Rust function through the C ABI.
	EncounterPlane = quaternary[conjunction.State[float64], conjunction.Cov3[float64], conjunction.Encounter[float64]](C.call_encounter_plane)
	// Principal2d calls the corresponding Rust function through the C ABI.
	Principal2d = ternary[float64, conjunction.Principal2[float64]](C.call_principal_2d)
	// Mahalanobis2d calls the corresponding Rust function through the C ABI.
	Mahalanobis2d = unary[conjunction.Encounter[float64], float64](C.call_mahalanobis_2d)
	// PcSmallRadius calls the corresponding Rust function through the C ABI.
	PcSmallRadius = binary[conjunction.Encounter[float64], float64, float64](C.call_pc_small_radius)
	// PcFoster calls the corresponding Rust function through the C ABI.
	PcFoster = binary[conjunction.Encounter[float64], float64, float64](C.call_pc_foster)
	// PcChan calls the corresponding Rust function through the C ABI.
	PcChan = binary[conjunction.Encounter[float64], float64, float64](C.call_pc_chan)
	// PcEqualAreaSquare calls the corresponding Rust function through the C ABI.
	PcEqualAreaSquare = binary[conjunction.Encounter[float64], float64, float64](C.call_pc_equal_area_square)
	// PcMaxSmallRadius calls the corresponding Rust function through the C ABI.
	PcMaxSmallRadius = binary[conjunction.Encounter[float64], float64, conjunction.PcMax[float64]](C.call_pc_max_small_radius)
	// NormalInterval calls the corresponding Rust function through the C ABI.
	NormalInterval = binary[float64, float64, float64](C.call_normal_interval)
	// NormalCentred calls the corresponding Rust function through the C ABI.
	NormalCentred = binary[float64, float64, float64](C.call_normal_centred)
	// ApsisGap calls the corresponding Rust function through the C ABI.
	ApsisGap = quaternary[float64, float64, float64](C.call_apsis_gap)
	// EncounterDuration calls the corresponding Rust function through the C ABI.
	EncounterDuration = ternary[float64, float64](C.call_encounter_duration)
	// ClosestApproachF32 calls the corresponding Rust function through the C ABI.
	ClosestApproachF32 = binary[conjunction.State[float32], conjunction.State[float32], conjunction.Approach[float32]](C.call_closest_approach_f32)
	// EncounterFrameF32 calls the corresponding Rust function through the C ABI.
	EncounterFrameF32 = binary[conjunction.State[float32], conjunction.State[float32], conjunction.Frame[float32]](C.call_encounter_frame_f32)
	// RtnFrameF32 calls the corresponding Rust function through the C ABI.
	RtnFrameF32 = unary[conjunction.State[float32], conjunction.Frame[float32]](C.call_rtn_frame_f32)
	// CovRtnToInertialF32 calls the corresponding Rust function through the C ABI.
	CovRtnToInertialF32 = binary[conjunction.State[float32], conjunction.Cov3[float32], conjunction.Cov3[float32]](C.call_cov_rtn_to_inertial_f32)
	// CovInertialToRtnF32 calls the corresponding Rust function through the C ABI.
	CovInertialToRtnF32 = binary[conjunction.State[float32], conjunction.Cov3[float32], conjunction.Cov3[float32]](C.call_cov_inertial_to_rtn_f32)
	// EncounterPlaneF32 calls the corresponding Rust function through the C ABI.
	EncounterPlaneF32 = quaternary[conjunction.State[float32], conjunction.Cov3[float32], conjunction.Encounter[float32]](C.call_encounter_plane_f32)
	// Principal2dF32 calls the corresponding Rust function through the C ABI.
	Principal2dF32 = ternary[float32, conjunction.Principal2[float32]](C.call_principal_2d_f32)
	// Mahalanobis2dF32 calls the corresponding Rust function through the C ABI.
	Mahalanobis2dF32 = unary[conjunction.Encounter[float32], float32](C.call_mahalanobis_2d_f32)
	// PcSmallRadiusF32 calls the corresponding Rust function through the C ABI.
	PcSmallRadiusF32 = binary[conjunction.Encounter[float32], float32, float32](C.call_pc_small_radius_f32)
	// PcFosterF32 calls the corresponding Rust function through the C ABI.
	PcFosterF32 = binary[conjunction.Encounter[float32], float32, float32](C.call_pc_foster_f32)
	// PcChanF32 calls the corresponding Rust function through the C ABI.
	PcChanF32 = binary[conjunction.Encounter[float32], float32, float32](C.call_pc_chan_f32)
	// PcEqualAreaSquareF32 calls the corresponding Rust function through the C ABI.
	PcEqualAreaSquareF32 = binary[conjunction.Encounter[float32], float32, float32](C.call_pc_equal_area_square_f32)
	// PcMaxSmallRadiusF32 calls the corresponding Rust function through the C ABI.
	PcMaxSmallRadiusF32 = binary[conjunction.Encounter[float32], float32, conjunction.PcMax[float32]](C.call_pc_max_small_radius_f32)
	// NormalIntervalF32 calls the corresponding Rust function through the C ABI.
	NormalIntervalF32 = binary[float32, float32, float32](C.call_normal_interval_f32)
	// NormalCentredF32 calls the corresponding Rust function through the C ABI.
	NormalCentredF32 = binary[float32, float32, float32](C.call_normal_centred_f32)
	// ApsisGapF32 calls the corresponding Rust function through the C ABI.
	ApsisGapF32 = quaternary[float32, float32, float32](C.call_apsis_gap_f32)
	// EncounterDurationF32 calls the corresponding Rust function through the C ABI.
	EncounterDurationF32 = ternary[float32, float32](C.call_encounter_duration_f32)
)
