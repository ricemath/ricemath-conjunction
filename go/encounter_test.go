package conjunction

import (
	"io/fs"
	"regexp"
	"strings"
	"testing"
)

// pendingGo lists the new uncertain-number functions of Rust that Go does not have yet.
// The Go row for uncertain numbers empties this list.
var pendingGo = map[string]bool{
	"normal_interval_u": true, "normal_interval_propagate": true,
	"normal_centred_u": true, "normal_centred_propagate": true,
	"normal_upper_tail_u": true, "normal_upper_tail_propagate": true,
	"normal_upper_quantile_u": true, "normal_upper_quantile_propagate": true,
	"normal_quantile_u": true, "normal_quantile_propagate": true,
	"apsis_gap_u": true, "apsis_gap_propagate": true,
	"encounter_duration_u": true, "encounter_duration_propagate": true,
	"pc_chan_u": true, "pc_chan_propagate": true,
	"pc_foster_u": true, "pc_foster_propagate": true,
	"pc_equal_area_square_u": true, "pc_equal_area_square_propagate": true,
	"pc_small_radius_u": true, "pc_small_radius_propagate": true,
	"principal_2d_u": true, "principal_2d_propagate": true,
	"pc_max_small_radius_u": true, "pc_max_small_radius_propagate": true,
	"pc_orientation_bounds_u": true, "pc_orientation_bounds_propagate": true,
	"pc_max_major_axis_u": true, "pc_max_major_axis_propagate": true,
	"pc_max_orientation_scale_u": true, "pc_max_orientation_scale_propagate": true,
	"pc_small_radius_scaled_u": true, "pc_small_radius_scaled_propagate": true,
	"pc_dilution_scales_u": true, "pc_dilution_scales_propagate": true,
}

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
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	check(t, len(ports) == 31, len(ports))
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
