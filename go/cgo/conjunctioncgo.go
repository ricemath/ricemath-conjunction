//go:build cgo

package conjunctioncgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_conjunction_capi.a -ldl -lpthread -lm
#include "ricemath_conjunction.h"
*/
import "C"

import (
	"fmt"

	conjunction "github.com/ricemath/ricemath-conjunction-rust/go"
)

// statusError reads only this call's detail. The field retains component names;
// argument position supplies the input name when the detail has no field.
func statusError(code C.int32_t, d *C.rm_conjunction_error_detail, names ...string) error {
	if code == 0 {
		return nil
	}
	field, reason := C.GoString(&d.field[0]), C.GoString(&d.reason[0])
	position := int(code/256) - 1
	if field == "" && position >= 0 && position < len(names) {
		field = names[position]
	}
	switch code & 255 {
	case C.RM_CONJUNCTION_INVALID_INPUT:
		return &conjunction.InvalidInputError{Name: field, Reason: reason}
	case C.RM_CONJUNCTION_NO_VALUE:
		return &conjunction.NoValueError{Reason: reason}
	case C.RM_CONJUNCTION_NO_CONVERGENCE:
		return &conjunction.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("conjunction C status %d: %s", int32(code), reason)
	}
}

func state(s conjunction.State[float64]) C.rm_conjunction_state {
	return C.rm_conjunction_state{r: [3]C.double{C.double(s.R[0]), C.double(s.R[1]), C.double(s.R[2])}, v: [3]C.double{C.double(s.V[0]), C.double(s.V[1]), C.double(s.V[2])}}
}

func cov3(s conjunction.Cov3[float64]) C.rm_conjunction_cov3 {
	return C.rm_conjunction_cov3{xx: C.double(s.Xx), xy: C.double(s.Xy), xz: C.double(s.Xz), yy: C.double(s.Yy), yz: C.double(s.Yz), zz: C.double(s.Zz)}
}

func encounter(s conjunction.Encounter[float64]) C.rm_conjunction_encounter {
	return C.rm_conjunction_encounter{xm: C.double(s.Xm), zm: C.double(s.Zm), sxx: C.double(s.Sxx), sxz: C.double(s.Sxz), szz: C.double(s.Szz)}
}

func fromCov3(s C.rm_conjunction_cov3) conjunction.Cov3[float64] {
	return conjunction.Cov3[float64]{Xx: float64(s.xx), Xy: float64(s.xy), Xz: float64(s.xz), Yy: float64(s.yy), Yz: float64(s.yz), Zz: float64(s.zz)}
}

func fromEncounter(s C.rm_conjunction_encounter) conjunction.Encounter[float64] {
	return conjunction.Encounter[float64]{Xm: float64(s.xm), Zm: float64(s.zm), Sxx: float64(s.sxx), Sxz: float64(s.sxz), Szz: float64(s.szz)}
}

func fromApproach(s C.rm_conjunction_approach) conjunction.Approach[float64] {
	return conjunction.Approach[float64]{T: float64(s.t), Miss: float64(s.miss), Speed: float64(s.speed)}
}

func fromFrame(s C.rm_conjunction_frame) conjunction.Frame[float64] {
	return conjunction.Frame[float64]{X: [3]float64{float64(s.x[0]), float64(s.x[1]), float64(s.x[2])}, Y: [3]float64{float64(s.y[0]), float64(s.y[1]), float64(s.y[2])}, Z: [3]float64{float64(s.z[0]), float64(s.z[1]), float64(s.z[2])}}
}

func fromPrincipal2(s C.rm_conjunction_principal2) conjunction.Principal2[float64] {
	return conjunction.Principal2[float64]{VarMajor: float64(s.var_major), VarMinor: float64(s.var_minor), Angle: float64(s.angle)}
}

func fromPcMax(s C.rm_conjunction_pc_max) conjunction.PcMax[float64] {
	return conjunction.PcMax[float64]{Pc: float64(s.pc), K: float64(s.k)}
}

// ClosestApproach calls the Rust closest_approach function with float64 inputs.
func ClosestApproach(s1 conjunction.State[float64], s2 conjunction.State[float64]) (conjunction.Approach[float64], error) {
	cs1 := state(s1)
	cs2 := state(s2)
	var out C.rm_conjunction_approach
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_closest_approach(&cs1, &cs2, &out, &detail)
	return fromApproach(out), statusError(code, &detail, "s1", "s2")
}

// EncounterFrame calls the Rust encounter_frame function with float64 inputs.
func EncounterFrame(s1 conjunction.State[float64], s2 conjunction.State[float64]) (conjunction.Frame[float64], error) {
	cs1 := state(s1)
	cs2 := state(s2)
	var out C.rm_conjunction_frame
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_encounter_frame(&cs1, &cs2, &out, &detail)
	return fromFrame(out), statusError(code, &detail, "s1", "s2")
}

// RtnFrame calls the Rust rtn_frame function with float64 inputs.
func RtnFrame(s conjunction.State[float64]) (conjunction.Frame[float64], error) {
	cs := state(s)
	var out C.rm_conjunction_frame
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_rtn_frame(&cs, &out, &detail)
	return fromFrame(out), statusError(code, &detail, "s")
}

// CovRtnToInertial calls the Rust cov_rtn_to_inertial function with float64 inputs.
func CovRtnToInertial(s conjunction.State[float64], c conjunction.Cov3[float64]) (conjunction.Cov3[float64], error) {
	cs := state(s)
	cc := cov3(c)
	var out C.rm_conjunction_cov3
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_cov_rtn_to_inertial(&cs, &cc, &out, &detail)
	return fromCov3(out), statusError(code, &detail, "s", "c")
}

// CovInertialToRtn calls the Rust cov_inertial_to_rtn function with float64 inputs.
func CovInertialToRtn(s conjunction.State[float64], c conjunction.Cov3[float64]) (conjunction.Cov3[float64], error) {
	cs := state(s)
	cc := cov3(c)
	var out C.rm_conjunction_cov3
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_cov_inertial_to_rtn(&cs, &cc, &out, &detail)
	return fromCov3(out), statusError(code, &detail, "s", "c")
}

// EncounterPlane calls the Rust encounter_plane function with float64 inputs.
func EncounterPlane(s1 conjunction.State[float64], s2 conjunction.State[float64], c1 conjunction.Cov3[float64], c2 conjunction.Cov3[float64]) (conjunction.Encounter[float64], error) {
	cs1 := state(s1)
	cs2 := state(s2)
	cc1 := cov3(c1)
	cc2 := cov3(c2)
	var out C.rm_conjunction_encounter
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_encounter_plane(&cs1, &cs2, &cc1, &cc2, &out, &detail)
	return fromEncounter(out), statusError(code, &detail, "s1", "s2", "c1", "c2")
}

// Principal2d calls the Rust principal_2d function with float64 inputs.
func Principal2d(sxx float64, sxy float64, syy float64) (conjunction.Principal2[float64], error) {
	var out C.rm_conjunction_principal2
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_principal_2d(C.double(sxx), C.double(sxy), C.double(syy), &out, &detail)
	return fromPrincipal2(out), statusError(code, &detail, "sxx", "sxy", "syy")
}

// Mahalanobis2d calls the Rust mahalanobis_2d function with float64 inputs.
func Mahalanobis2d(e conjunction.Encounter[float64]) (float64, error) {
	ce := encounter(e)
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_mahalanobis_2d(&ce, &out, &detail)
	return float64(out), statusError(code, &detail, "e")
}

// PcSmallRadius calls the Rust pc_small_radius function with float64 inputs.
func PcSmallRadius(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := encounter(e)
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_small_radius(&ce, C.double(r), &out, &detail)
	return float64(out), statusError(code, &detail, "e", "r")
}

// PcFoster calls the Rust pc_foster function with float64 inputs.
func PcFoster(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := encounter(e)
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_foster(&ce, C.double(r), &out, &detail)
	return float64(out), statusError(code, &detail, "e", "r")
}

// PcChan calls the Rust pc_chan function with float64 inputs.
func PcChan(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := encounter(e)
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_chan(&ce, C.double(r), &out, &detail)
	return float64(out), statusError(code, &detail, "e", "r")
}

// PcEqualAreaSquare calls the Rust pc_equal_area_square function with float64 inputs.
func PcEqualAreaSquare(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := encounter(e)
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_equal_area_square(&ce, C.double(r), &out, &detail)
	return float64(out), statusError(code, &detail, "e", "r")
}

// PcMaxSmallRadius calls the Rust pc_max_small_radius function with float64 inputs.
func PcMaxSmallRadius(e conjunction.Encounter[float64], r float64) (conjunction.PcMax[float64], error) {
	ce := encounter(e)
	var out C.rm_conjunction_pc_max
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_max_small_radius(&ce, C.double(r), &out, &detail)
	return fromPcMax(out), statusError(code, &detail, "e", "r")
}

// NormalInterval calls the Rust normal_interval function with float64 inputs.
func NormalInterval(lo float64, hi float64) (float64, error) {
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_normal_interval(C.double(lo), C.double(hi), &out, &detail)
	return float64(out), statusError(code, &detail, "lo", "hi")
}

// NormalCentred calls the Rust normal_centred function with float64 inputs.
func NormalCentred(centre float64, half float64) (float64, error) {
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_normal_centred(C.double(centre), C.double(half), &out, &detail)
	return float64(out), statusError(code, &detail, "centre", "half")
}

// ApsisGap calls the Rust apsis_gap function with float64 inputs.
func ApsisGap(a1 float64, e1 float64, a2 float64, e2 float64) (float64, error) {
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_apsis_gap(C.double(a1), C.double(e1), C.double(a2), C.double(e2), &out, &detail)
	return float64(out), statusError(code, &detail, "a1", "e1", "a2", "e2")
}

// EncounterDuration calls the Rust encounter_duration function with float64 inputs.
func EncounterDuration(miss float64, speed float64, d float64) (float64, error) {
	var out C.double
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_encounter_duration(C.double(miss), C.double(speed), C.double(d), &out, &detail)
	return float64(out), statusError(code, &detail, "miss", "speed", "d")
}

func stateF32(s conjunction.State[float32]) C.rm_conjunction_state_f32 {
	return C.rm_conjunction_state_f32{r: [3]C.float{C.float(s.R[0]), C.float(s.R[1]), C.float(s.R[2])}, v: [3]C.float{C.float(s.V[0]), C.float(s.V[1]), C.float(s.V[2])}}
}

func cov3F32(s conjunction.Cov3[float32]) C.rm_conjunction_cov3_f32 {
	return C.rm_conjunction_cov3_f32{xx: C.float(s.Xx), xy: C.float(s.Xy), xz: C.float(s.Xz), yy: C.float(s.Yy), yz: C.float(s.Yz), zz: C.float(s.Zz)}
}

func encounterF32(s conjunction.Encounter[float32]) C.rm_conjunction_encounter_f32 {
	return C.rm_conjunction_encounter_f32{xm: C.float(s.Xm), zm: C.float(s.Zm), sxx: C.float(s.Sxx), sxz: C.float(s.Sxz), szz: C.float(s.Szz)}
}

func fromCov3F32(s C.rm_conjunction_cov3_f32) conjunction.Cov3[float32] {
	return conjunction.Cov3[float32]{Xx: float32(s.xx), Xy: float32(s.xy), Xz: float32(s.xz), Yy: float32(s.yy), Yz: float32(s.yz), Zz: float32(s.zz)}
}

func fromEncounterF32(s C.rm_conjunction_encounter_f32) conjunction.Encounter[float32] {
	return conjunction.Encounter[float32]{Xm: float32(s.xm), Zm: float32(s.zm), Sxx: float32(s.sxx), Sxz: float32(s.sxz), Szz: float32(s.szz)}
}

func fromApproachF32(s C.rm_conjunction_approach_f32) conjunction.Approach[float32] {
	return conjunction.Approach[float32]{T: float32(s.t), Miss: float32(s.miss), Speed: float32(s.speed)}
}

func fromFrameF32(s C.rm_conjunction_frame_f32) conjunction.Frame[float32] {
	return conjunction.Frame[float32]{X: [3]float32{float32(s.x[0]), float32(s.x[1]), float32(s.x[2])}, Y: [3]float32{float32(s.y[0]), float32(s.y[1]), float32(s.y[2])}, Z: [3]float32{float32(s.z[0]), float32(s.z[1]), float32(s.z[2])}}
}

func fromPrincipal2F32(s C.rm_conjunction_principal2_f32) conjunction.Principal2[float32] {
	return conjunction.Principal2[float32]{VarMajor: float32(s.var_major), VarMinor: float32(s.var_minor), Angle: float32(s.angle)}
}

func fromPcMaxF32(s C.rm_conjunction_pc_max_f32) conjunction.PcMax[float32] {
	return conjunction.PcMax[float32]{Pc: float32(s.pc), K: float32(s.k)}
}

// ClosestApproachF32 calls the Rust closest_approach function with float32 inputs.
func ClosestApproachF32(s1 conjunction.State[float32], s2 conjunction.State[float32]) (conjunction.Approach[float32], error) {
	cs1 := stateF32(s1)
	cs2 := stateF32(s2)
	var out C.rm_conjunction_approach_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_closest_approach_f32(&cs1, &cs2, &out, &detail)
	return fromApproachF32(out), statusError(code, &detail, "s1", "s2")
}

// EncounterFrameF32 calls the Rust encounter_frame function with float32 inputs.
func EncounterFrameF32(s1 conjunction.State[float32], s2 conjunction.State[float32]) (conjunction.Frame[float32], error) {
	cs1 := stateF32(s1)
	cs2 := stateF32(s2)
	var out C.rm_conjunction_frame_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_encounter_frame_f32(&cs1, &cs2, &out, &detail)
	return fromFrameF32(out), statusError(code, &detail, "s1", "s2")
}

// RtnFrameF32 calls the Rust rtn_frame function with float32 inputs.
func RtnFrameF32(s conjunction.State[float32]) (conjunction.Frame[float32], error) {
	cs := stateF32(s)
	var out C.rm_conjunction_frame_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_rtn_frame_f32(&cs, &out, &detail)
	return fromFrameF32(out), statusError(code, &detail, "s")
}

// CovRtnToInertialF32 calls the Rust cov_rtn_to_inertial function with float32 inputs.
func CovRtnToInertialF32(s conjunction.State[float32], c conjunction.Cov3[float32]) (conjunction.Cov3[float32], error) {
	cs := stateF32(s)
	cc := cov3F32(c)
	var out C.rm_conjunction_cov3_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_cov_rtn_to_inertial_f32(&cs, &cc, &out, &detail)
	return fromCov3F32(out), statusError(code, &detail, "s", "c")
}

// CovInertialToRtnF32 calls the Rust cov_inertial_to_rtn function with float32 inputs.
func CovInertialToRtnF32(s conjunction.State[float32], c conjunction.Cov3[float32]) (conjunction.Cov3[float32], error) {
	cs := stateF32(s)
	cc := cov3F32(c)
	var out C.rm_conjunction_cov3_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_cov_inertial_to_rtn_f32(&cs, &cc, &out, &detail)
	return fromCov3F32(out), statusError(code, &detail, "s", "c")
}

// EncounterPlaneF32 calls the Rust encounter_plane function with float32 inputs.
func EncounterPlaneF32(s1 conjunction.State[float32], s2 conjunction.State[float32], c1 conjunction.Cov3[float32], c2 conjunction.Cov3[float32]) (conjunction.Encounter[float32], error) {
	cs1 := stateF32(s1)
	cs2 := stateF32(s2)
	cc1 := cov3F32(c1)
	cc2 := cov3F32(c2)
	var out C.rm_conjunction_encounter_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_encounter_plane_f32(&cs1, &cs2, &cc1, &cc2, &out, &detail)
	return fromEncounterF32(out), statusError(code, &detail, "s1", "s2", "c1", "c2")
}

// Principal2dF32 calls the Rust principal_2d function with float32 inputs.
func Principal2dF32(sxx float32, sxy float32, syy float32) (conjunction.Principal2[float32], error) {
	var out C.rm_conjunction_principal2_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_principal_2d_f32(C.float(sxx), C.float(sxy), C.float(syy), &out, &detail)
	return fromPrincipal2F32(out), statusError(code, &detail, "sxx", "sxy", "syy")
}

// Mahalanobis2dF32 calls the Rust mahalanobis_2d function with float32 inputs.
func Mahalanobis2dF32(e conjunction.Encounter[float32]) (float32, error) {
	ce := encounterF32(e)
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_mahalanobis_2d_f32(&ce, &out, &detail)
	return float32(out), statusError(code, &detail, "e")
}

// PcSmallRadiusF32 calls the Rust pc_small_radius function with float32 inputs.
func PcSmallRadiusF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := encounterF32(e)
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_small_radius_f32(&ce, C.float(r), &out, &detail)
	return float32(out), statusError(code, &detail, "e", "r")
}

// PcFosterF32 calls the Rust pc_foster function with float32 inputs.
func PcFosterF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := encounterF32(e)
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_foster_f32(&ce, C.float(r), &out, &detail)
	return float32(out), statusError(code, &detail, "e", "r")
}

// PcChanF32 calls the Rust pc_chan function with float32 inputs.
func PcChanF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := encounterF32(e)
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_chan_f32(&ce, C.float(r), &out, &detail)
	return float32(out), statusError(code, &detail, "e", "r")
}

// PcEqualAreaSquareF32 calls the Rust pc_equal_area_square function with float32 inputs.
func PcEqualAreaSquareF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := encounterF32(e)
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_equal_area_square_f32(&ce, C.float(r), &out, &detail)
	return float32(out), statusError(code, &detail, "e", "r")
}

// PcMaxSmallRadiusF32 calls the Rust pc_max_small_radius function with float32 inputs.
func PcMaxSmallRadiusF32(e conjunction.Encounter[float32], r float32) (conjunction.PcMax[float32], error) {
	ce := encounterF32(e)
	var out C.rm_conjunction_pc_max_f32
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_pc_max_small_radius_f32(&ce, C.float(r), &out, &detail)
	return fromPcMaxF32(out), statusError(code, &detail, "e", "r")
}

// NormalIntervalF32 calls the Rust normal_interval function with float32 inputs.
func NormalIntervalF32(lo float32, hi float32) (float32, error) {
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_normal_interval_f32(C.float(lo), C.float(hi), &out, &detail)
	return float32(out), statusError(code, &detail, "lo", "hi")
}

// NormalCentredF32 calls the Rust normal_centred function with float32 inputs.
func NormalCentredF32(centre float32, half float32) (float32, error) {
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_normal_centred_f32(C.float(centre), C.float(half), &out, &detail)
	return float32(out), statusError(code, &detail, "centre", "half")
}

// ApsisGapF32 calls the Rust apsis_gap function with float32 inputs.
func ApsisGapF32(a1 float32, e1 float32, a2 float32, e2 float32) (float32, error) {
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_apsis_gap_f32(C.float(a1), C.float(e1), C.float(a2), C.float(e2), &out, &detail)
	return float32(out), statusError(code, &detail, "a1", "e1", "a2", "e2")
}

// EncounterDurationF32 calls the Rust encounter_duration function with float32 inputs.
func EncounterDurationF32(miss float32, speed float32, d float32) (float32, error) {
	var out C.float
	var detail C.rm_conjunction_error_detail
	code := C.rm_conjunction_encounter_duration_f32(C.float(miss), C.float(speed), C.float(d), &out, &detail)
	return float32(out), statusError(code, &detail, "miss", "speed", "d")
}
