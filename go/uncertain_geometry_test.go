package conjunction

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

type geomForm struct {
	propagate func(v, u []float64, c [][]float64) (MultiUncertain[float64], error)
	measured  func(m []Measured[float64]) (MultiUncertain[float64], error)
	f32       func(v, u []float32) (MultiUncertain[float32], error)
}

func geomForms() map[string]geomForm {
	return map[string]geomForm{
		"closest_approach":     {ClosestApproachPropagate[float64], ClosestApproachU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return ClosestApproachPropagate(v, u, nil) }},
		"encounter_frame":      {EncounterFramePropagate[float64], EncounterFrameU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return EncounterFramePropagate(v, u, nil) }},
		"rtn_frame":            {RtnFramePropagate[float64], RtnFrameU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return RtnFramePropagate(v, u, nil) }},
		"cov_rtn_to_inertial":  {CovRtnToInertialPropagate[float64], CovRtnToInertialU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return CovRtnToInertialPropagate(v, u, nil) }},
		"cov_inertial_to_rtn":  {CovInertialToRtnPropagate[float64], CovInertialToRtnU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return CovInertialToRtnPropagate(v, u, nil) }},
		"encounter_plane_rtn":  {EncounterPlaneRtnPropagate[float64], EncounterPlaneRtnU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return EncounterPlaneRtnPropagate(v, u, nil) }},
		"encounter_plane":      {EncounterPlanePropagate[float64], EncounterPlaneU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return EncounterPlanePropagate(v, u, nil) }},
		"relative_state_rtn":   {RelativeStateRtnPropagate[float64], RelativeStateRtnU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return RelativeStateRtnPropagate(v, u, nil) }},
		"miss_vector_rtn":      {MissVectorRtnPropagate[float64], MissVectorRtnU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return MissVectorRtnPropagate(v, u, nil) }},
		"mahalanobis_2d":       {Mahalanobis2dPropagate[float64], Mahalanobis2dU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return Mahalanobis2dPropagate(v, u, nil) }},
		"ellipsoid_entry_exit": {EllipsoidEntryExitPropagate[float64], EllipsoidEntryExitU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return EllipsoidEntryExitPropagate(v, u, nil) }},
		"ellipsoid_duration":   {EllipsoidDurationPropagate[float64], EllipsoidDurationU[float64], func(v, u []float32) (MultiUncertain[float32], error) { return EllipsoidDurationPropagate(v, u, nil) }},
	}
}

func geomClose(got, want []float64, tol float64) bool {
	if len(got) != len(want) {
		return false
	}
	top := 0.0
	for _, w := range want {
		top = math.Max(top, math.Abs(w))
	}
	for i := range got {
		if math.Abs(got[i]-want[i]) > tol*top+1e-300 {
			return false
		}
	}
	return true
}

func flat2(m [][]float64) []float64 {
	var out []float64
	for _, r := range m {
		out = append(out, r...)
	}
	return out
}

// Scenario: Geometry reference table replay (tolerances of tests/uncertain_geometry.rs).
func TestUncertainGeometryReplay(t *testing.T) {
	forms := geomForms()
	seen := map[string]bool{}
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_geometry.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		c := strings.Split(line, "\t")
		form, ok := forms[c[0]]
		check(t, ok, "no Go form for", c[0])
		seen[c[0]] = true
		v, u := numbers(t, c[2]), numbers(t, c[3])
		rho := must[float64](t)(strconv.ParseFloat(c[1], 64))
		var corr [][]float64
		if rho > 0 {
			corr = make([][]float64, len(v))
			for i := range corr {
				corr[i] = make([]float64, len(v))
				for j := range corr[i] {
					corr[i][j] = 1
					if i != j {
						corr[i][j] = math.Pow(rho, math.Abs(float64(i-j)))
					}
				}
			}
		}
		p, err := form.propagate(v, u, corr)
		check(t, err == nil, c[0], err)
		to64 := func(m [][]float64) []float64 { return flat2(m) }
		check(t, geomClose(p.Value, numbers(t, c[4]), 1e-12), c[0], "value", p.Value)
		check(t, geomClose(to64(toJac(p.Jacobian)), numbers(t, c[5]), 1e-6), c[0], "jacobian")
		check(t, geomClose(to64(toJac(p.Covariance)), numbers(t, c[6]), 1e-6), c[0], "covariance")
		check(t, geomClose(p.StdDev, numbers(t, c[7]), 1e-6), c[0], "std_dev")
		if corr == nil {
			m := make([]Measured[float64], len(v))
			for i := range m {
				m[i] = Measured[float64]{Value: v[i], StdDev: u[i]}
			}
			q := must[MultiUncertain[float64]](t)(form.measured(m))
			check(t, geomClose(q.StdDev, p.StdDev, 0) && geomClose(q.Value, p.Value, 0), c[0], "U form equals Propagate")
		}
	}
	check(t, len(seen) == len(forms), len(seen), len(forms))
}

func toJac(m [][]float64) [][]float64 { return m }

// Scenario: Geometry invalid input gives the error of the folder.
func TestUncertainGeometryInvalid(t *testing.T) {
	var invalid *InvalidInputError
	var gone *UnavailableError
	var bad *BadCorrelationError
	for name, form := range geomForms() {
		_, err := form.propagate([]float64{1}, []float64{0}, nil)
		check(t, errors.As(err, &invalid), name, "short input", err)
	}
	f := geomForms()["rtn_frame"]
	v := []float64{7000, 0, 0, 0, 7.5, 0}
	_, err := f.propagate(v, []float64{0, 0, 0, 0, 0, -1}, nil)
	check(t, errors.As(err, &invalid) && invalid.Name == "std_dev", err)
	_, err = f.propagate(v, make([]float64, 6), [][]float64{{1}})
	check(t, errors.As(err, &bad), err)
	_, err = f.propagate([]float64{0, 0, 0, 0, 7.5, 0}, make([]float64, 6), nil)
	check(t, errors.Is(err, ErrNoValue), "plain error", err)
	// Zero miss: the encounter x axis has no derivative.
	z := []float64{7000, 0, 0, 0, 7.5, 0, 7000, 0, 0, 0, 7.6, 0}
	_, err = geomForms()["encounter_frame"].propagate(z, make([]float64, 12), nil)
	check(t, err == nil || errors.As(err, &gone) || errors.As(err, &invalid), err)
	// f32 nominal equals the plain call bit for bit.
	s := State[float32]{R: [3]float32{7000, 0, 0}, V: [3]float32{0, 7.5, 0}}
	want := must[Frame[float32]](t)(RtnFrame(s))
	got := must[MultiUncertain[float32]](t)(geomForms()["rtn_frame"].f32([]float32{7000, 0, 0, 0, 7.5, 0}, make([]float32, 6)))
	check(t, got.Value[0] == want.X[0] && got.Value[4] == want.Y[1], got.Value)
}
