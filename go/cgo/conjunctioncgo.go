//go:build cgo

package conjunctioncgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm
#include "ricemath_conjunction.h"
// Each trampoline reads a numeric-only aggregate with the C ABI layout.
#define BRIDGES(S, T) \
static int32_t call_closest_approach##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s1; rm_conjunction_state##S s2; } *a = in; return rm_conjunction_closest_approach##S(&a->s1, &a->s2, out, d); } \
static int32_t call_encounter_frame##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s1; rm_conjunction_state##S s2; } *a = in; return rm_conjunction_encounter_frame##S(&a->s1, &a->s2, out, d); } \
static int32_t call_rtn_frame##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s; } *a = in; return rm_conjunction_rtn_frame##S(&a->s, out, d); } \
static int32_t call_cov_rtn_to_inertial##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s; rm_conjunction_cov3##S c; } *a = in; return rm_conjunction_cov_rtn_to_inertial##S(&a->s, &a->c, out, d); } \
static int32_t call_cov_inertial_to_rtn##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s; rm_conjunction_cov3##S c; } *a = in; return rm_conjunction_cov_inertial_to_rtn##S(&a->s, &a->c, out, d); } \
static int32_t call_encounter_plane##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_state##S s1; rm_conjunction_state##S s2; rm_conjunction_cov3##S c1; rm_conjunction_cov3##S c2; } *a = in; return rm_conjunction_encounter_plane##S(&a->s1, &a->s2, &a->c1, &a->c2, out, d); } \
static int32_t call_principal_2d##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T sxx; T sxy; T syy; } *a = in; return rm_conjunction_principal_2d##S(a->sxx, a->sxy, a->syy, out, d); } \
static int32_t call_mahalanobis_2d##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; } *a = in; return rm_conjunction_mahalanobis_2d##S(&a->e, out, d); } \
static int32_t call_pc_small_radius##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_small_radius##S(&a->e, a->r, out, d); } \
static int32_t call_pc_foster##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_foster##S(&a->e, a->r, out, d); } \
static int32_t call_pc_chan##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_chan##S(&a->e, a->r, out, d); } \
static int32_t call_pc_equal_area_square##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_equal_area_square##S(&a->e, a->r, out, d); } \
static int32_t call_pc_max_small_radius##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { rm_conjunction_encounter##S e; T r; } *a = in; return rm_conjunction_pc_max_small_radius##S(&a->e, a->r, out, d); } \
static int32_t call_normal_interval##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T lo; T hi; } *a = in; return rm_conjunction_normal_interval##S(a->lo, a->hi, out, d); } \
static int32_t call_normal_centred##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T centre; T half; } *a = in; return rm_conjunction_normal_centred##S(a->centre, a->half, out, d); } \
static int32_t call_apsis_gap##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T a1; T e1; T a2; T e2; } *a = in; return rm_conjunction_apsis_gap##S(a->a1, a->e1, a->a2, a->e2, out, d); } \
static int32_t call_encounter_duration##S(void *in, void *out, rm_conjunction_error_detail *d) { struct { T miss; T speed; T d; } *a = in; return rm_conjunction_encounter_duration##S(a->miss, a->speed, a->d, out, d); }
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

// invoke is the only unsafe boundary. Its private callers use numeric structs
// whose field order, widths, and alignment match the corresponding C aggregates.
// C reads inputs and writes output and detail synchronously; it retains no pointers.
func invoke[O, I any](fn unsafe.Pointer, in I) (out O, err error) {
	var detail C.rm_conjunction_error_detail
	code := C.dispatch(fn, unsafe.Pointer(&in), unsafe.Pointer(&out), &detail)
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

// ClosestApproach calls the corresponding Rust function through the C ABI.
func ClosestApproach(s1 conjunction.State[float64], s2 conjunction.State[float64]) (conjunction.Approach[float64], error) {
	return invoke[conjunction.Approach[float64]](C.call_closest_approach, struct{ S1, S2 conjunction.State[float64] }{s1, s2})
}

// EncounterFrame calls the corresponding Rust function through the C ABI.
func EncounterFrame(s1 conjunction.State[float64], s2 conjunction.State[float64]) (conjunction.Frame[float64], error) {
	return invoke[conjunction.Frame[float64]](C.call_encounter_frame, struct{ S1, S2 conjunction.State[float64] }{s1, s2})
}

// RtnFrame calls the corresponding Rust function through the C ABI.
func RtnFrame(s conjunction.State[float64]) (conjunction.Frame[float64], error) {
	return invoke[conjunction.Frame[float64]](C.call_rtn_frame, struct{ S conjunction.State[float64] }{s})
}

// CovRtnToInertial calls the corresponding Rust function through the C ABI.
func CovRtnToInertial(s conjunction.State[float64], c conjunction.Cov3[float64]) (conjunction.Cov3[float64], error) {
	return invoke[conjunction.Cov3[float64]](C.call_cov_rtn_to_inertial, struct {
		S conjunction.State[float64]
		C conjunction.Cov3[float64]
	}{s, c})
}

// CovInertialToRtn calls the corresponding Rust function through the C ABI.
func CovInertialToRtn(s conjunction.State[float64], c conjunction.Cov3[float64]) (conjunction.Cov3[float64], error) {
	return invoke[conjunction.Cov3[float64]](C.call_cov_inertial_to_rtn, struct {
		S conjunction.State[float64]
		C conjunction.Cov3[float64]
	}{s, c})
}

// EncounterPlane calls the corresponding Rust function through the C ABI.
func EncounterPlane(s1 conjunction.State[float64], s2 conjunction.State[float64], c1 conjunction.Cov3[float64], c2 conjunction.Cov3[float64]) (conjunction.Encounter[float64], error) {
	return invoke[conjunction.Encounter[float64]](C.call_encounter_plane, struct {
		S1, S2 conjunction.State[float64]
		C1, C2 conjunction.Cov3[float64]
	}{s1, s2, c1, c2})
}

// Principal2d calls the corresponding Rust function through the C ABI.
func Principal2d(sxx float64, sxy float64, syy float64) (conjunction.Principal2[float64], error) {
	return invoke[conjunction.Principal2[float64]](C.call_principal_2d, struct{ SXX, SXY, SYY float64 }{sxx, sxy, syy})
}

// Mahalanobis2d calls the corresponding Rust function through the C ABI.
func Mahalanobis2d(e conjunction.Encounter[float64]) (float64, error) {
	return invoke[float64](C.call_mahalanobis_2d, struct {
		E conjunction.Encounter[float64]
	}{e})
}

// PcSmallRadius calls the corresponding Rust function through the C ABI.
func PcSmallRadius(e conjunction.Encounter[float64], r float64) (float64, error) {
	return invoke[float64](C.call_pc_small_radius, struct {
		E conjunction.Encounter[float64]
		R float64
	}{e, r})
}

// PcFoster calls the corresponding Rust function through the C ABI.
func PcFoster(e conjunction.Encounter[float64], r float64) (float64, error) {
	return invoke[float64](C.call_pc_foster, struct {
		E conjunction.Encounter[float64]
		R float64
	}{e, r})
}

// PcChan calls the corresponding Rust function through the C ABI.
func PcChan(e conjunction.Encounter[float64], r float64) (float64, error) {
	return invoke[float64](C.call_pc_chan, struct {
		E conjunction.Encounter[float64]
		R float64
	}{e, r})
}

// PcEqualAreaSquare calls the corresponding Rust function through the C ABI.
func PcEqualAreaSquare(e conjunction.Encounter[float64], r float64) (float64, error) {
	return invoke[float64](C.call_pc_equal_area_square, struct {
		E conjunction.Encounter[float64]
		R float64
	}{e, r})
}

// PcMaxSmallRadius calls the corresponding Rust function through the C ABI.
func PcMaxSmallRadius(e conjunction.Encounter[float64], r float64) (conjunction.PcMax[float64], error) {
	return invoke[conjunction.PcMax[float64]](C.call_pc_max_small_radius, struct {
		E conjunction.Encounter[float64]
		R float64
	}{e, r})
}

// NormalInterval calls the corresponding Rust function through the C ABI.
func NormalInterval(lo float64, hi float64) (float64, error) {
	return invoke[float64](C.call_normal_interval, struct{ LO, HI float64 }{lo, hi})
}

// NormalCentred calls the corresponding Rust function through the C ABI.
func NormalCentred(centre float64, half float64) (float64, error) {
	return invoke[float64](C.call_normal_centred, struct{ CENTRE, HALF float64 }{centre, half})
}

// ApsisGap calls the corresponding Rust function through the C ABI.
func ApsisGap(a1 float64, e1 float64, a2 float64, e2 float64) (float64, error) {
	return invoke[float64](C.call_apsis_gap, struct{ A1, E1, A2, E2 float64 }{a1, e1, a2, e2})
}

// EncounterDuration calls the corresponding Rust function through the C ABI.
func EncounterDuration(miss float64, speed float64, d float64) (float64, error) {
	return invoke[float64](C.call_encounter_duration, struct{ MISS, SPEED, D float64 }{miss, speed, d})
}

// ClosestApproachF32 calls the corresponding Rust function through the C ABI.
func ClosestApproachF32(s1 conjunction.State[float32], s2 conjunction.State[float32]) (conjunction.Approach[float32], error) {
	return invoke[conjunction.Approach[float32]](C.call_closest_approach_f32, struct{ S1, S2 conjunction.State[float32] }{s1, s2})
}

// EncounterFrameF32 calls the corresponding Rust function through the C ABI.
func EncounterFrameF32(s1 conjunction.State[float32], s2 conjunction.State[float32]) (conjunction.Frame[float32], error) {
	return invoke[conjunction.Frame[float32]](C.call_encounter_frame_f32, struct{ S1, S2 conjunction.State[float32] }{s1, s2})
}

// RtnFrameF32 calls the corresponding Rust function through the C ABI.
func RtnFrameF32(s conjunction.State[float32]) (conjunction.Frame[float32], error) {
	return invoke[conjunction.Frame[float32]](C.call_rtn_frame_f32, struct{ S conjunction.State[float32] }{s})
}

// CovRtnToInertialF32 calls the corresponding Rust function through the C ABI.
func CovRtnToInertialF32(s conjunction.State[float32], c conjunction.Cov3[float32]) (conjunction.Cov3[float32], error) {
	return invoke[conjunction.Cov3[float32]](C.call_cov_rtn_to_inertial_f32, struct {
		S conjunction.State[float32]
		C conjunction.Cov3[float32]
	}{s, c})
}

// CovInertialToRtnF32 calls the corresponding Rust function through the C ABI.
func CovInertialToRtnF32(s conjunction.State[float32], c conjunction.Cov3[float32]) (conjunction.Cov3[float32], error) {
	return invoke[conjunction.Cov3[float32]](C.call_cov_inertial_to_rtn_f32, struct {
		S conjunction.State[float32]
		C conjunction.Cov3[float32]
	}{s, c})
}

// EncounterPlaneF32 calls the corresponding Rust function through the C ABI.
func EncounterPlaneF32(s1 conjunction.State[float32], s2 conjunction.State[float32], c1 conjunction.Cov3[float32], c2 conjunction.Cov3[float32]) (conjunction.Encounter[float32], error) {
	return invoke[conjunction.Encounter[float32]](C.call_encounter_plane_f32, struct {
		S1, S2 conjunction.State[float32]
		C1, C2 conjunction.Cov3[float32]
	}{s1, s2, c1, c2})
}

// Principal2dF32 calls the corresponding Rust function through the C ABI.
func Principal2dF32(sxx float32, sxy float32, syy float32) (conjunction.Principal2[float32], error) {
	return invoke[conjunction.Principal2[float32]](C.call_principal_2d_f32, struct{ SXX, SXY, SYY float32 }{sxx, sxy, syy})
}

// Mahalanobis2dF32 calls the corresponding Rust function through the C ABI.
func Mahalanobis2dF32(e conjunction.Encounter[float32]) (float32, error) {
	return invoke[float32](C.call_mahalanobis_2d_f32, struct {
		E conjunction.Encounter[float32]
	}{e})
}

// PcSmallRadiusF32 calls the corresponding Rust function through the C ABI.
func PcSmallRadiusF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	return invoke[float32](C.call_pc_small_radius_f32, struct {
		E conjunction.Encounter[float32]
		R float32
	}{e, r})
}

// PcFosterF32 calls the corresponding Rust function through the C ABI.
func PcFosterF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	return invoke[float32](C.call_pc_foster_f32, struct {
		E conjunction.Encounter[float32]
		R float32
	}{e, r})
}

// PcChanF32 calls the corresponding Rust function through the C ABI.
func PcChanF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	return invoke[float32](C.call_pc_chan_f32, struct {
		E conjunction.Encounter[float32]
		R float32
	}{e, r})
}

// PcEqualAreaSquareF32 calls the corresponding Rust function through the C ABI.
func PcEqualAreaSquareF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	return invoke[float32](C.call_pc_equal_area_square_f32, struct {
		E conjunction.Encounter[float32]
		R float32
	}{e, r})
}

// PcMaxSmallRadiusF32 calls the corresponding Rust function through the C ABI.
func PcMaxSmallRadiusF32(e conjunction.Encounter[float32], r float32) (conjunction.PcMax[float32], error) {
	return invoke[conjunction.PcMax[float32]](C.call_pc_max_small_radius_f32, struct {
		E conjunction.Encounter[float32]
		R float32
	}{e, r})
}

// NormalIntervalF32 calls the corresponding Rust function through the C ABI.
func NormalIntervalF32(lo float32, hi float32) (float32, error) {
	return invoke[float32](C.call_normal_interval_f32, struct{ LO, HI float32 }{lo, hi})
}

// NormalCentredF32 calls the corresponding Rust function through the C ABI.
func NormalCentredF32(centre float32, half float32) (float32, error) {
	return invoke[float32](C.call_normal_centred_f32, struct{ CENTRE, HALF float32 }{centre, half})
}

// ApsisGapF32 calls the corresponding Rust function through the C ABI.
func ApsisGapF32(a1 float32, e1 float32, a2 float32, e2 float32) (float32, error) {
	return invoke[float32](C.call_apsis_gap_f32, struct{ A1, E1, A2, E2 float32 }{a1, e1, a2, e2})
}

// EncounterDurationF32 calls the corresponding Rust function through the C ABI.
func EncounterDurationF32(miss float32, speed float32, d float32) (float32, error) {
	return invoke[float32](C.call_encounter_duration_f32, struct{ MISS, SPEED, D float32 }{miss, speed, d})
}
