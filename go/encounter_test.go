package conjunction

import (
	"io/fs"
	"regexp"
	"strings"
	"testing"
)

// pendingGo lists the new uncertain-number functions of Rust that Go does not have yet.
// The Go row for uncertain numbers empties this list.
var pendingGo = map[string]bool{}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"closest_approach": ClosestApproach[float64], "encounter_frame": EncounterFrame[float64], "rtn_frame": RtnFrame[float64],
		"cov_rtn_to_inertial": CovRtnToInertial[float64], "cov_inertial_to_rtn": CovInertialToRtn[float64],
		"encounter_plane_rtn": EncounterPlaneRtn[float64], "relative_state_rtn": RelativeStateRtn[float64], "miss_vector_rtn": MissVectorRtn[float64],
		"encounter_plane": EncounterPlane[float64], "principal_2d": Principal2d[float64], "mahalanobis_2d": Mahalanobis2d[float64], "pc_small_radius": PcSmallRadius[float64],
		"pc_foster": PcFoster[float64], "pc_chan": PcChan[float64], "pc_equal_area_square": PcEqualAreaSquare[float64],
		"pc_max_small_radius": PcMaxSmallRadius[float64], "pc_orientation_bounds": PcOrientationBounds[float64], "pc_max_major_axis": PcMaxMajorAxis[float64],
		"pc_monte_carlo": PcMonteCarlo[float64], "pc_max_orientation_scale": PcMaxOrientationScale[float64], "pc_small_radius_scaled": PcSmallRadiusScaled[float64], "pc_dilution_scales": PcDilutionScales[float64],
		"normal_interval": NormalInterval[float64], "normal_centred": NormalCentred[float64], "normal_upper_tail": NormalUpperTail[float64],
		"normal_upper_quantile": NormalUpperQuantile[float64], "normal_quantile": NormalQuantile[float64], "apsis_gap": ApsisGap[float64],
		"encounter_duration": EncounterDuration[float64], "ellipsoid_entry_exit": EllipsoidEntryExit[float64], "ellipsoid_duration": EllipsoidDuration[float64],
	}
	for name, port := range map[string]any{
		"normal_interval_u":                  NormalIntervalU[float64],
		"normal_interval_propagate":          NormalIntervalPropagate[float64],
		"normal_centred_u":                   NormalCentredU[float64],
		"normal_centred_propagate":           NormalCentredPropagate[float64],
		"normal_upper_tail_u":                NormalUpperTailU[float64],
		"normal_upper_tail_propagate":        NormalUpperTailPropagate[float64],
		"normal_upper_quantile_u":            NormalUpperQuantileU[float64],
		"normal_upper_quantile_propagate":    NormalUpperQuantilePropagate[float64],
		"normal_quantile_u":                  NormalQuantileU[float64],
		"normal_quantile_propagate":          NormalQuantilePropagate[float64],
		"apsis_gap_u":                        ApsisGapU[float64],
		"apsis_gap_propagate":                ApsisGapPropagate[float64],
		"encounter_duration_u":               EncounterDurationU[float64],
		"encounter_duration_propagate":       EncounterDurationPropagate[float64],
		"pc_chan_u":                          PcChanU[float64],
		"pc_chan_propagate":                  PcChanPropagate[float64],
		"pc_foster_u":                        PcFosterU[float64],
		"pc_foster_propagate":                PcFosterPropagate[float64],
		"pc_equal_area_square_u":             PcEqualAreaSquareU[float64],
		"pc_equal_area_square_propagate":     PcEqualAreaSquarePropagate[float64],
		"pc_small_radius_u":                  PcSmallRadiusU[float64],
		"pc_small_radius_propagate":          PcSmallRadiusPropagate[float64],
		"principal_2d_u":                     Principal2dU[float64],
		"principal_2d_propagate":             Principal2dPropagate[float64],
		"pc_max_small_radius_u":              PcMaxSmallRadiusU[float64],
		"pc_max_small_radius_propagate":      PcMaxSmallRadiusPropagate[float64],
		"pc_orientation_bounds_u":            PcOrientationBoundsU[float64],
		"pc_orientation_bounds_propagate":    PcOrientationBoundsPropagate[float64],
		"pc_max_major_axis_u":                PcMaxMajorAxisU[float64],
		"pc_max_major_axis_propagate":        PcMaxMajorAxisPropagate[float64],
		"pc_max_orientation_scale_u":         PcMaxOrientationScaleU[float64],
		"pc_max_orientation_scale_propagate": PcMaxOrientationScalePropagate[float64],
		"pc_small_radius_scaled_u":           PcSmallRadiusScaledU[float64],
		"pc_small_radius_scaled_propagate":   PcSmallRadiusScaledPropagate[float64],
		"pc_dilution_scales_u":               PcDilutionScalesU[float64],
		"pc_dilution_scales_propagate":       PcDilutionScalesPropagate[float64],
	} {
		ports[name] = port
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	check(t, len(ports) == 31+36, len(ports))
	seen := map[string]bool{}
	for _, module := range strings.Fields("alfano approach chan encounter foster gauss2 monte_carlo normal screen square") {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		check(t, err == nil, err)
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if pendingGo[name] {
				if ports[name] != nil {
					t.Errorf("%s has a Go function: remove it from pendingGo", name)
				}
				seen[name] = true
				continue
			}
			if ports[name] == nil {
				t.Errorf("no Go port for %s", name)
			}
			delete(ports, name)
		}
	}
	check(t, len(ports) == 0, ports)
	for name := range pendingGo {
		if !seen[name] {
			t.Errorf("pendingGo names %s, which is not in Rust", name)
		}
	}
}
