package conjunction

import (
	"errors"
	"io"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"closest_approach": ClosestApproach[float64], "encounter_frame": EncounterFrame[float64], "rtn_frame": RtnFrame[float64],
		"cov_rtn_to_inertial": CovRtnToInertial[float64], "cov_inertial_to_rtn": CovInertialToRtn[float64],
		"encounter_plane_rtn": EncounterPlaneRtn[float64], "relative_state_rtn": RelativeStateRtn[float64], "miss_vector_rtn": MissVectorRtn[float64],
		"encounter_plane": EncounterPlane[float64], "principal_2d": Principal2d[float64], "mahalanobis_2d": Mahalanobis2d[float64], "pc_small_radius": PcSmallRadius[float64],
		"pc_foster": PcFoster[float64], "pc_chan": PcChan[float64], "pc_equal_area_square": PcEqualAreaSquare[float64],
		"pc_max_small_radius": PcMaxSmallRadius[float64], "pc_orientation_bounds": PcOrientationBounds[float64], "pc_max_major_axis": PcMaxMajorAxis[float64],
		"pc_max_orientation_scale": PcMaxOrientationScale[float64], "pc_small_radius_scaled": PcSmallRadiusScaled[float64], "pc_dilution_scales": PcDilutionScales[float64],
		"normal_interval": NormalInterval[float64], "normal_centred": NormalCentred[float64], "normal_upper_tail": NormalUpperTail[float64],
		"normal_upper_quantile": NormalUpperQuantile[float64], "normal_quantile": NormalQuantile[float64], "apsis_gap": ApsisGap[float64],
		"encounter_duration": EncounterDuration[float64], "ellipsoid_entry_exit": EllipsoidEntryExit[float64], "ellipsoid_duration": EllipsoidDuration[float64],
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	seen := make(map[string]bool)
	for _, module := range strings.Fields("alfano approach chan encounter foster gauss2 normal screen square") {
		file, err := os.OpenInRoot("../src", module+".rs")
		geometryOK(t, err)
		data, readErr := io.ReadAll(file)
		geometryOK(t, errors.Join(readErr, file.Close()))
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if ports[name] == nil {
				t.Errorf("no Go port for %s", name)
			}
			if seen[name] {
				t.Errorf("duplicate %s", name)
			}
			seen[name] = true
		}
	}
	for name := range ports {
		if !seen[name] {
			t.Errorf("no Rust function for %s", name)
		}
	}
	if len(ports) != 30 {
		t.Fatalf("got %d ports", len(ports))
	}
}

func encounterScenes[T Float]() [][24]T {
	return [][24]T{
		{0, 0, 0, 0, 0, 0, 40, 12, 0, -8, 0, 0, 16, -4, 2, 8, 2, 4, 8, 2, -1, 8, 2, 8},
		{4, 8, 12, 4, 0, 0, 16, -8, 16, 0, 4, 4, 12, 2, -1, 8, 1, 8, 4, -1, 2, 8, -1, 4},
		{0, 0, 0, 0, 0, 0, 8, 4, 4, 4, 2, 1, 8, 1, 2, 12, -2, 8, 16, -2, 1, 4, 1, 8},
		{-16, 8, 4, 2, -2, 4, -12, 12, 8, -4, 2, -4, 20, 4, -4, 16, 2, 12, 8, -2, 4, 12, -2, 16},
	}
}
func encounterValues[T Float](e Encounter[T]) [5]T { return [5]T{e.Xm, e.Zm, e.Sxx, e.Sxz, e.Szz} }
func TestEncounterPlaneProperties(t *testing.T) {
	for i, row := range encounterScenes[float64]() {
		s1, s2, c1, c2 := geometryState(row[:]), geometryState(row[6:]), geometryCov(row[12:]), geometryCov(row[18:])
		a, err := EncounterPlane(s1, s2, c1, c2)
		geometryOK(t, err)
		if a.Sxx < 0 || a.Szz < 0 || a.Sxx*a.Szz-a.Sxz*a.Sxz < 0 {
			t.Fatal("not semidefinite")
		}
		b, err := EncounterPlane(s1, s2, c2, c1)
		geometryOK(t, err)
		for j, v := range encounterValues(a) {
			if math.Float64bits(v) != math.Float64bits(encounterValues(b)[j]) {
				t.Fatal("covariance swap bits")
			}
		}
		eye := Cov3[float64]{4, 0, 0, 4, 0, 4}
		iso, err := EncounterPlane(s1, s2, eye, eye)
		geometryOK(t, err)
		geometryNear(t, iso.Sxx, 8, 8e-14)
		geometryNear(t, iso.Szz, 8, 8e-14)
		geometryNear(t, iso.Sxz, 0, 4e-14)
		small := encounterScenes[float32]()[i]
		near, err := EncounterPlane(geometryState(small[:]), geometryState(small[6:]), geometryCov(small[12:]), geometryCov(small[18:]))
		geometryOK(t, err)
		for j, v := range encounterValues(near) {
			want := encounterValues(a)[j]
			geometryNear(t, float64(v), want, 1e-4*math.Max(math.Abs(float64(v)), math.Abs(want)))
		}
		rotated, err := EncounterPlane(rotateGeometryState(s1), rotateGeometryState(s2), rotateGeometryCov(c1), rotateGeometryCov(c2))
		geometryOK(t, err)
		for j, v := range encounterValues(rotated) {
			want := encounterValues(a)[j]
			geometryNear(t, v, want, 1e-12*math.Max(math.Abs(v), math.Abs(want)))
		}
		c1.Xx = -1
		_, err = EncounterPlane(s1, s2, c1, c2)
		geometryError(t, err, "c1")
		_, err = EncounterPlane(s1, s1, c2, c2)
		geometryError(t, err, "")
	}
}

func rotateGeometryState(s State[float64]) State[float64] {
	c, q := math.Cos(math.Pi/6), math.Sin(math.Pi/6)
	rotate := func(v [3]float64) [3]float64 { return [3]float64{c*v[0] - q*v[1], q*v[0] + c*v[1], v[2]} }
	return State[float64]{rotate(s.R), rotate(s.V)}
}

func rotateGeometryCov(m Cov3[float64]) Cov3[float64] {
	c, s := math.Cos(math.Pi/6), math.Sin(math.Pi/6)
	cc, ss, cs := c*c, s*s, c*s
	return Cov3[float64]{cc*m.Xx - 2*cs*m.Xy + ss*m.Yy, cs*(m.Xx-m.Yy) + (cc-ss)*m.Xy, c*m.Xz - s*m.Yz, ss*m.Xx + 2*cs*m.Xy + cc*m.Yy, s*m.Xz + c*m.Yz, m.Zz}
}
