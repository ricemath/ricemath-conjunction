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

// invoke owns the output and detail for one synchronous C call. C retains no pointers.
func invoke[O any](call func(*O, *C.rm_conjunction_error_detail) C.int32_t) (out O, err error) {
	var detail C.rm_conjunction_error_detail
	code := call(&out, &detail)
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

func toState(v conjunction.State[float64]) C.rm_conjunction_state {
	return C.rm_conjunction_state{r: [3]C.double{C.double(v.R[0]), C.double(v.R[1]), C.double(v.R[2])}, v: [3]C.double{C.double(v.V[0]), C.double(v.V[1]), C.double(v.V[2])}}
}

func toCov3(v conjunction.Cov3[float64]) C.rm_conjunction_cov3 {
	return C.rm_conjunction_cov3{xx: C.double(v.Xx), xy: C.double(v.Xy), xz: C.double(v.Xz), yy: C.double(v.Yy), yz: C.double(v.Yz), zz: C.double(v.Zz)}
}

func toEncounter(v conjunction.Encounter[float64]) C.rm_conjunction_encounter {
	return C.rm_conjunction_encounter{xm: C.double(v.Xm), zm: C.double(v.Zm), sxx: C.double(v.Sxx), sxz: C.double(v.Sxz), szz: C.double(v.Szz)}
}

// ClosestApproach returns the Rust closest_approach result through the C library.
func ClosestApproach(s1 conjunction.State[float64], s2 conjunction.State[float64]) (conjunction.Approach[float64], error) {
	cs1 := toState(s1)
	cs2 := toState(s2)
	out, err := invoke(func(out *C.rm_conjunction_approach, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_closest_approach(&cs1, &cs2, out, detail)
	})
	return conjunction.Approach[float64]{T: float64(out.t), Miss: float64(out.miss), Speed: float64(out.speed)}, err
}

// EncounterFrame returns the Rust encounter_frame result through the C library.
func EncounterFrame(s1 conjunction.State[float64], s2 conjunction.State[float64]) (conjunction.Frame[float64], error) {
	cs1 := toState(s1)
	cs2 := toState(s2)
	out, err := invoke(func(out *C.rm_conjunction_frame, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_encounter_frame(&cs1, &cs2, out, detail)
	})
	return conjunction.Frame[float64]{X: [3]float64{float64(out.x[0]), float64(out.x[1]), float64(out.x[2])}, Y: [3]float64{float64(out.y[0]), float64(out.y[1]), float64(out.y[2])}, Z: [3]float64{float64(out.z[0]), float64(out.z[1]), float64(out.z[2])}}, err
}

// RtnFrame returns the Rust rtn_frame result through the C library.
func RtnFrame(s conjunction.State[float64]) (conjunction.Frame[float64], error) {
	cs := toState(s)
	out, err := invoke(func(out *C.rm_conjunction_frame, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_rtn_frame(&cs, out, detail)
	})
	return conjunction.Frame[float64]{X: [3]float64{float64(out.x[0]), float64(out.x[1]), float64(out.x[2])}, Y: [3]float64{float64(out.y[0]), float64(out.y[1]), float64(out.y[2])}, Z: [3]float64{float64(out.z[0]), float64(out.z[1]), float64(out.z[2])}}, err
}

// CovRtnToInertial returns the Rust cov_rtn_to_inertial result through the C library.
func CovRtnToInertial(s conjunction.State[float64], c conjunction.Cov3[float64]) (conjunction.Cov3[float64], error) {
	cs := toState(s)
	cc := toCov3(c)
	out, err := invoke(func(out *C.rm_conjunction_cov3, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_cov_rtn_to_inertial(&cs, &cc, out, detail)
	})
	return conjunction.Cov3[float64]{Xx: float64(out.xx), Xy: float64(out.xy), Xz: float64(out.xz), Yy: float64(out.yy), Yz: float64(out.yz), Zz: float64(out.zz)}, err
}

// CovInertialToRtn returns the Rust cov_inertial_to_rtn result through the C library.
func CovInertialToRtn(s conjunction.State[float64], c conjunction.Cov3[float64]) (conjunction.Cov3[float64], error) {
	cs := toState(s)
	cc := toCov3(c)
	out, err := invoke(func(out *C.rm_conjunction_cov3, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_cov_inertial_to_rtn(&cs, &cc, out, detail)
	})
	return conjunction.Cov3[float64]{Xx: float64(out.xx), Xy: float64(out.xy), Xz: float64(out.xz), Yy: float64(out.yy), Yz: float64(out.yz), Zz: float64(out.zz)}, err
}

// EncounterPlane returns the Rust encounter_plane result through the C library.
func EncounterPlane(s1 conjunction.State[float64], s2 conjunction.State[float64], c1 conjunction.Cov3[float64], c2 conjunction.Cov3[float64]) (conjunction.Encounter[float64], error) {
	cs1 := toState(s1)
	cs2 := toState(s2)
	cc1 := toCov3(c1)
	cc2 := toCov3(c2)
	out, err := invoke(func(out *C.rm_conjunction_encounter, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_encounter_plane(&cs1, &cs2, &cc1, &cc2, out, detail)
	})
	return conjunction.Encounter[float64]{Xm: float64(out.xm), Zm: float64(out.zm), Sxx: float64(out.sxx), Sxz: float64(out.sxz), Szz: float64(out.szz)}, err
}

// Principal2d returns the Rust principal_2d result through the C library.
func Principal2d(sxx float64, sxy float64, syy float64) (conjunction.Principal2[float64], error) {
	out, err := invoke(func(out *C.rm_conjunction_principal2, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_principal_2d(C.double(sxx), C.double(sxy), C.double(syy), out, detail)
	})
	return conjunction.Principal2[float64]{VarMajor: float64(out.var_major), VarMinor: float64(out.var_minor), Angle: float64(out.angle)}, err
}

// Mahalanobis2d returns the Rust mahalanobis_2d result through the C library.
func Mahalanobis2d(e conjunction.Encounter[float64]) (float64, error) {
	ce := toEncounter(e)
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_mahalanobis_2d(&ce, out, detail)
	})
	return float64(out), err
}

// PcSmallRadius returns the Rust pc_small_radius result through the C library.
func PcSmallRadius(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := toEncounter(e)
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_small_radius(&ce, C.double(r), out, detail)
	})
	return float64(out), err
}

// PcFoster returns the Rust pc_foster result through the C library.
func PcFoster(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := toEncounter(e)
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_foster(&ce, C.double(r), out, detail)
	})
	return float64(out), err
}

// PcChan returns the Rust pc_chan result through the C library.
func PcChan(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := toEncounter(e)
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_chan(&ce, C.double(r), out, detail)
	})
	return float64(out), err
}

// PcEqualAreaSquare returns the Rust pc_equal_area_square result through the C library.
func PcEqualAreaSquare(e conjunction.Encounter[float64], r float64) (float64, error) {
	ce := toEncounter(e)
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_equal_area_square(&ce, C.double(r), out, detail)
	})
	return float64(out), err
}

// PcMaxSmallRadius returns the Rust pc_max_small_radius result through the C library.
func PcMaxSmallRadius(e conjunction.Encounter[float64], r float64) (conjunction.PcMax[float64], error) {
	ce := toEncounter(e)
	out, err := invoke(func(out *C.rm_conjunction_pc_max, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_max_small_radius(&ce, C.double(r), out, detail)
	})
	return conjunction.PcMax[float64]{Pc: float64(out.pc), K: float64(out.k)}, err
}

// NormalInterval returns the Rust normal_interval result through the C library.
func NormalInterval(lo float64, hi float64) (float64, error) {
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_normal_interval(C.double(lo), C.double(hi), out, detail)
	})
	return float64(out), err
}

// NormalCentred returns the Rust normal_centred result through the C library.
func NormalCentred(centre float64, half float64) (float64, error) {
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_normal_centred(C.double(centre), C.double(half), out, detail)
	})
	return float64(out), err
}

// ApsisGap returns the Rust apsis_gap result through the C library.
func ApsisGap(a1 float64, e1 float64, a2 float64, e2 float64) (float64, error) {
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_apsis_gap(C.double(a1), C.double(e1), C.double(a2), C.double(e2), out, detail)
	})
	return float64(out), err
}

// EncounterDuration returns the Rust encounter_duration result through the C library.
func EncounterDuration(miss float64, speed float64, d float64) (float64, error) {
	out, err := invoke(func(out *C.double, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_encounter_duration(C.double(miss), C.double(speed), C.double(d), out, detail)
	})
	return float64(out), err
}

func toStateF32(v conjunction.State[float32]) C.rm_conjunction_state_f32 {
	return C.rm_conjunction_state_f32{r: [3]C.float{C.float(v.R[0]), C.float(v.R[1]), C.float(v.R[2])}, v: [3]C.float{C.float(v.V[0]), C.float(v.V[1]), C.float(v.V[2])}}
}

func toCov3F32(v conjunction.Cov3[float32]) C.rm_conjunction_cov3_f32 {
	return C.rm_conjunction_cov3_f32{xx: C.float(v.Xx), xy: C.float(v.Xy), xz: C.float(v.Xz), yy: C.float(v.Yy), yz: C.float(v.Yz), zz: C.float(v.Zz)}
}

func toEncounterF32(v conjunction.Encounter[float32]) C.rm_conjunction_encounter_f32 {
	return C.rm_conjunction_encounter_f32{xm: C.float(v.Xm), zm: C.float(v.Zm), sxx: C.float(v.Sxx), sxz: C.float(v.Sxz), szz: C.float(v.Szz)}
}

// ClosestApproachF32 returns the Rust closest_approach result through the C library.
func ClosestApproachF32(s1 conjunction.State[float32], s2 conjunction.State[float32]) (conjunction.Approach[float32], error) {
	cs1 := toStateF32(s1)
	cs2 := toStateF32(s2)
	out, err := invoke(func(out *C.rm_conjunction_approach_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_closest_approach_f32(&cs1, &cs2, out, detail)
	})
	return conjunction.Approach[float32]{T: float32(out.t), Miss: float32(out.miss), Speed: float32(out.speed)}, err
}

// EncounterFrameF32 returns the Rust encounter_frame result through the C library.
func EncounterFrameF32(s1 conjunction.State[float32], s2 conjunction.State[float32]) (conjunction.Frame[float32], error) {
	cs1 := toStateF32(s1)
	cs2 := toStateF32(s2)
	out, err := invoke(func(out *C.rm_conjunction_frame_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_encounter_frame_f32(&cs1, &cs2, out, detail)
	})
	return conjunction.Frame[float32]{X: [3]float32{float32(out.x[0]), float32(out.x[1]), float32(out.x[2])}, Y: [3]float32{float32(out.y[0]), float32(out.y[1]), float32(out.y[2])}, Z: [3]float32{float32(out.z[0]), float32(out.z[1]), float32(out.z[2])}}, err
}

// RtnFrameF32 returns the Rust rtn_frame result through the C library.
func RtnFrameF32(s conjunction.State[float32]) (conjunction.Frame[float32], error) {
	cs := toStateF32(s)
	out, err := invoke(func(out *C.rm_conjunction_frame_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_rtn_frame_f32(&cs, out, detail)
	})
	return conjunction.Frame[float32]{X: [3]float32{float32(out.x[0]), float32(out.x[1]), float32(out.x[2])}, Y: [3]float32{float32(out.y[0]), float32(out.y[1]), float32(out.y[2])}, Z: [3]float32{float32(out.z[0]), float32(out.z[1]), float32(out.z[2])}}, err
}

// CovRtnToInertialF32 returns the Rust cov_rtn_to_inertial result through the C library.
func CovRtnToInertialF32(s conjunction.State[float32], c conjunction.Cov3[float32]) (conjunction.Cov3[float32], error) {
	cs := toStateF32(s)
	cc := toCov3F32(c)
	out, err := invoke(func(out *C.rm_conjunction_cov3_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_cov_rtn_to_inertial_f32(&cs, &cc, out, detail)
	})
	return conjunction.Cov3[float32]{Xx: float32(out.xx), Xy: float32(out.xy), Xz: float32(out.xz), Yy: float32(out.yy), Yz: float32(out.yz), Zz: float32(out.zz)}, err
}

// CovInertialToRtnF32 returns the Rust cov_inertial_to_rtn result through the C library.
func CovInertialToRtnF32(s conjunction.State[float32], c conjunction.Cov3[float32]) (conjunction.Cov3[float32], error) {
	cs := toStateF32(s)
	cc := toCov3F32(c)
	out, err := invoke(func(out *C.rm_conjunction_cov3_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_cov_inertial_to_rtn_f32(&cs, &cc, out, detail)
	})
	return conjunction.Cov3[float32]{Xx: float32(out.xx), Xy: float32(out.xy), Xz: float32(out.xz), Yy: float32(out.yy), Yz: float32(out.yz), Zz: float32(out.zz)}, err
}

// EncounterPlaneF32 returns the Rust encounter_plane result through the C library.
func EncounterPlaneF32(s1 conjunction.State[float32], s2 conjunction.State[float32], c1 conjunction.Cov3[float32], c2 conjunction.Cov3[float32]) (conjunction.Encounter[float32], error) {
	cs1 := toStateF32(s1)
	cs2 := toStateF32(s2)
	cc1 := toCov3F32(c1)
	cc2 := toCov3F32(c2)
	out, err := invoke(func(out *C.rm_conjunction_encounter_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_encounter_plane_f32(&cs1, &cs2, &cc1, &cc2, out, detail)
	})
	return conjunction.Encounter[float32]{Xm: float32(out.xm), Zm: float32(out.zm), Sxx: float32(out.sxx), Sxz: float32(out.sxz), Szz: float32(out.szz)}, err
}

// Principal2dF32 returns the Rust principal_2d result through the C library.
func Principal2dF32(sxx float32, sxy float32, syy float32) (conjunction.Principal2[float32], error) {
	out, err := invoke(func(out *C.rm_conjunction_principal2_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_principal_2d_f32(C.float(sxx), C.float(sxy), C.float(syy), out, detail)
	})
	return conjunction.Principal2[float32]{VarMajor: float32(out.var_major), VarMinor: float32(out.var_minor), Angle: float32(out.angle)}, err
}

// Mahalanobis2dF32 returns the Rust mahalanobis_2d result through the C library.
func Mahalanobis2dF32(e conjunction.Encounter[float32]) (float32, error) {
	ce := toEncounterF32(e)
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_mahalanobis_2d_f32(&ce, out, detail)
	})
	return float32(out), err
}

// PcSmallRadiusF32 returns the Rust pc_small_radius result through the C library.
func PcSmallRadiusF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := toEncounterF32(e)
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_small_radius_f32(&ce, C.float(r), out, detail)
	})
	return float32(out), err
}

// PcFosterF32 returns the Rust pc_foster result through the C library.
func PcFosterF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := toEncounterF32(e)
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_foster_f32(&ce, C.float(r), out, detail)
	})
	return float32(out), err
}

// PcChanF32 returns the Rust pc_chan result through the C library.
func PcChanF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := toEncounterF32(e)
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_chan_f32(&ce, C.float(r), out, detail)
	})
	return float32(out), err
}

// PcEqualAreaSquareF32 returns the Rust pc_equal_area_square result through the C library.
func PcEqualAreaSquareF32(e conjunction.Encounter[float32], r float32) (float32, error) {
	ce := toEncounterF32(e)
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_equal_area_square_f32(&ce, C.float(r), out, detail)
	})
	return float32(out), err
}

// PcMaxSmallRadiusF32 returns the Rust pc_max_small_radius result through the C library.
func PcMaxSmallRadiusF32(e conjunction.Encounter[float32], r float32) (conjunction.PcMax[float32], error) {
	ce := toEncounterF32(e)
	out, err := invoke(func(out *C.rm_conjunction_pc_max_f32, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_pc_max_small_radius_f32(&ce, C.float(r), out, detail)
	})
	return conjunction.PcMax[float32]{Pc: float32(out.pc), K: float32(out.k)}, err
}

// NormalIntervalF32 returns the Rust normal_interval result through the C library.
func NormalIntervalF32(lo float32, hi float32) (float32, error) {
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_normal_interval_f32(C.float(lo), C.float(hi), out, detail)
	})
	return float32(out), err
}

// NormalCentredF32 returns the Rust normal_centred result through the C library.
func NormalCentredF32(centre float32, half float32) (float32, error) {
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_normal_centred_f32(C.float(centre), C.float(half), out, detail)
	})
	return float32(out), err
}

// ApsisGapF32 returns the Rust apsis_gap result through the C library.
func ApsisGapF32(a1 float32, e1 float32, a2 float32, e2 float32) (float32, error) {
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_apsis_gap_f32(C.float(a1), C.float(e1), C.float(a2), C.float(e2), out, detail)
	})
	return float32(out), err
}

// EncounterDurationF32 returns the Rust encounter_duration result through the C library.
func EncounterDurationF32(miss float32, speed float32, d float32) (float32, error) {
	out, err := invoke(func(out *C.float, detail *C.rm_conjunction_error_detail) C.int32_t {
		return C.rm_conjunction_encounter_duration_f32(C.float(miss), C.float(speed), C.float(d), out, detail)
	})
	return float32(out), err
}
