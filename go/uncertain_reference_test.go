package conjunction

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"
)

type refForm struct {
	propagate func(v, u []float64, c [][]float64, field string) (Uncertain[float64], error)
	measured  func(m []Measured[float64], field string) (Uncertain[float64], error)
}

func pick(field string, lo, hi Uncertain[float64]) Uncertain[float64] {
	if field == "lo" || field == "pc" {
		return lo
	}
	return hi
}

func refSingle(p func(v, u []float64, c [][]float64) (Uncertain[float64], error),
	m func(a []Measured[float64]) (Uncertain[float64], error),
) refForm {
	return refForm{
		func(v, u []float64, c [][]float64, _ string) (Uncertain[float64], error) { return p(v, u, c) },
		func(a []Measured[float64], _ string) (Uncertain[float64], error) { return m(a) },
	}
}

func refPair(p func(v, u []float64, c [][]float64) (PairUncertain[float64], error),
	m func(a []Measured[float64]) (PairUncertain[float64], error),
) refForm {
	return refForm{
		func(v, u []float64, c [][]float64, f string) (Uncertain[float64], error) {
			r, err := p(v, u, c)
			return pick(f, r.Lo, r.Hi), err
		},
		func(a []Measured[float64], f string) (Uncertain[float64], error) {
			r, err := m(a)
			return pick(f, r.Lo, r.Hi), err
		},
	}
}

func refMaxed(p func(v, u []float64, c [][]float64) (PcMaxUncertain[float64], error),
	m func(a []Measured[float64]) (PcMaxUncertain[float64], error),
) refForm {
	return refForm{
		func(v, u []float64, c [][]float64, f string) (Uncertain[float64], error) {
			r, err := p(v, u, c)
			return pick(f, r.Pc, r.K), err
		},
		func(a []Measured[float64], f string) (Uncertain[float64], error) {
			r, err := m(a)
			return pick(f, r.Pc, r.K), err
		},
	}
}

func refForms() map[string]refForm {
	forms := refFormsAnalytic()
	for name, form := range refFormsPc() {
		forms[name] = form
	}
	return forms
}

func refFormsAnalytic() map[string]refForm {
	return map[string]refForm{
		"normal_interval":       refSingle(NormalIntervalPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return NormalIntervalU(a[0], a[1]) }),
		"normal_centred":        refSingle(NormalCentredPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return NormalCentredU(a[0], a[1]) }),
		"normal_upper_tail":     refSingle(NormalUpperTailPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return NormalUpperTailU(a[0]) }),
		"normal_upper_quantile": refSingle(NormalUpperQuantilePropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return NormalUpperQuantileU(a[0]) }),
		"normal_quantile":       refSingle(NormalQuantilePropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return NormalQuantileU(a[0]) }),
		"apsis_gap":             refSingle(ApsisGapPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return ApsisGapU(a[0], a[1], a[2], a[3]) }),
		"encounter_duration":    refSingle(EncounterDurationPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) { return EncounterDurationU(a[0], a[1], a[2]) }),
		"pc_chan": refSingle(PcChanPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) {
			return PcChanU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_foster": refSingle(PcFosterPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) {
			return PcFosterU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_equal_area_square": refSingle(PcEqualAreaSquarePropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) {
			return PcEqualAreaSquareU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
	}
}

func refFormsPc() map[string]refForm {
	return map[string]refForm{
		"pc_small_radius": refSingle(PcSmallRadiusPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) {
			return PcSmallRadiusU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_small_radius_scaled": refSingle(PcSmallRadiusScaledPropagate[float64], func(a []Measured[float64]) (Uncertain[float64], error) {
			return PcSmallRadiusScaledU(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
		}),
		"principal_2d": {
			func(v, u []float64, c [][]float64, _ string) (Uncertain[float64], error) {
				r, err := Principal2dPropagate(v, u, c)
				return r.VarMajor, err
			},
			func(a []Measured[float64], _ string) (Uncertain[float64], error) {
				r, err := Principal2dU(a[0], a[1], a[2])
				return r.VarMajor, err
			},
		},
		"pc_max_small_radius": refMaxed(PcMaxSmallRadiusPropagate[float64], func(a []Measured[float64]) (PcMaxUncertain[float64], error) {
			return PcMaxSmallRadiusU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_max_major_axis": refMaxed(PcMaxMajorAxisPropagate[float64], func(a []Measured[float64]) (PcMaxUncertain[float64], error) {
			return PcMaxMajorAxisU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_max_orientation_scale": refMaxed(PcMaxOrientationScalePropagate[float64], func(a []Measured[float64]) (PcMaxUncertain[float64], error) {
			return PcMaxOrientationScaleU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_orientation_bounds": refPair(PcOrientationBoundsPropagate[float64], func(a []Measured[float64]) (PairUncertain[float64], error) {
			return PcOrientationBoundsU(a[0], a[1], a[2], a[3], a[4], a[5])
		}),
		"pc_dilution_scales": refPair(PcDilutionScalesPropagate[float64], func(a []Measured[float64]) (PairUncertain[float64], error) {
			return PcDilutionScalesU(a[0], a[1], a[2], a[3], a[4], a[5], a[6])
		}),
	}
}

func numbers(t *testing.T, text string) []float64 {
	fields := strings.Fields(text)
	out := make([]float64, 0, len(fields))
	for _, s := range fields {
		out = append(out, must[float64](t)(strconv.ParseFloat(s, 64)))
	}
	return out
}

func refClose(got, want float64) bool { return math.Abs(got-want) <= 1e-9*math.Abs(want) }

// Scenario: Reference table replay (tests/features/go_uncertainty_api.feature).
// The table is read from its place in the repository, so no copy is made.
func TestUncertainReferenceReplay(t *testing.T) {
	forms := refForms()
	seen := map[string]bool{}
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_reference.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		cells := strings.Split(line, "\t")
		name := strings.TrimSuffix(strings.TrimSuffix(cells[0], "_propagate"), "_u")
		form, ok := forms[name]
		if !ok {
			t.Errorf("no Go form for %s", cells[0])
			continue
		}
		seen[name] = true
		variant, field, _ := strings.Cut(cells[1], "/")
		v, u, g := numbers(t, cells[2]), numbers(t, cells[3]), numbers(t, cells[4])
		sigma, value := must[float64](t)(strconv.ParseFloat(cells[5], 64)), must[float64](t)(strconv.ParseFloat(cells[6], 64))
		var corr [][]float64
		if variant == "linked" {
			corr = make([][]float64, len(v))
			for i := range corr {
				corr[i] = make([]float64, len(v))
				for j := range corr[i] {
					corr[i][j] = 1
				}
			}
		}
		p, err := form.propagate(v, u, corr, field)
		check(t, err == nil && p.Err == nil, cells[0], variant, err, p.Err)
		check(t, refClose(p.StdDev, sigma) && refClose(p.Value, value), cells[0], variant, p.StdDev, sigma, p.Value, value)
		for i, want := range g {
			check(t, refClose(p.Gradient[i], want), cells[0], variant, i, p.Gradient[i], want)
		}
		if strings.HasSuffix(cells[0], "_u") {
			m := make([]Measured[float64], len(v))
			for i := range m {
				m[i] = must[Measured[float64]](t)(NewMeasured(v[i], u[i]))
			}
			q, err := form.measured(m, field)
			check(t, err == nil && sameUncertain(q, p), cells[0], err, q, p)
		}
	}
	check(t, len(seen) == len(forms), len(seen), len(forms))
}

// Scenario: Nominal result parity.
func TestUncertainNominalParity(t *testing.T) {
	e := Encounter[float64]{Xm: 0.4, Zm: 0.2, Sxx: 0.09, Sxz: 0.01, Szz: 0.04}
	plain := must[float64](t)(PcChan(e, 0.05))
	got := must[Uncertain[float64]](t)(PcChanU(Exact(e.Xm), Exact(e.Zm), Exact(e.Sxx), Exact(e.Sxz), Exact(e.Szz), Exact(0.05)))
	check(t, math.Float64bits(got.Value) == math.Float64bits(plain) && got.StdDev == 0, got.Value, plain)
	tail := must[float64](t)(NormalQuantile(0.3))
	q := must[Uncertain[float64]](t)(NormalQuantileU(Exact(0.3)))
	check(t, math.Float64bits(q.Value) == math.Float64bits(tail) && q.StdDev == 0 && q.Gradient[0] == 0, q)
	f32 := must[Uncertain[float32]](t)(NormalIntervalU(Exact(float32(-1)), Exact(float32(1))))
	check(t, f32.Value == must[float32](t)(NormalInterval(float32(-1), float32(1))))
}

// Scenario: Rust diagnostic parity.
func TestUncertainDiagnosticParity(t *testing.T) {
	var invalid *InvalidInputError
	_, err := NormalQuantileU(Measured[float64]{Value: 1.5})
	check(t, errors.As(err, &invalid) && invalid.Name == "p", err)
	_, err = NormalIntervalPropagate([]float64{0, 1}, []float64{0.1, -1}, nil)
	check(t, errors.As(err, &invalid) && invalid.Name == "std_dev", err)
	var bad *BadCorrelationError
	_, err = NormalIntervalPropagate([]float64{0, 1}, []float64{0.1, 0.1}, [][]float64{{1, 2}, {2, 1}})
	check(t, errors.As(err, &bad), err)
	w := must[Uncertain[float64]](t)(NormalQuantileU(Measured[float64]{Value: 0.001, StdDev: 0.001}))
	check(t, w.Warning != nil && w.Warning.String() == "near_limit: p", w.Warning)
	var gone *UnavailableError
	_, err = EncounterDurationU(Measured[float64]{Value: 1, StdDev: 0.1}, Exact(2.0), Exact(1.0))
	check(t, errors.As(err, &gone), err)
	r := must[Principal2Uncertain[float64]](t)(Principal2dU(Measured[float64]{Value: 1, StdDev: 0.1}, Exact(0.0), Exact(1.0)))
	check(t, r.Angle.Err != nil && r.VarMajor.Err != nil, r)
}

// sameUncertain compares two results field by field, with the errors compared by identity.
func sameUncertain(a, b Uncertain[float64]) bool {
	if !errors.Is(a.Err, b.Err) {
		return false
	}
	return reflect.DeepEqual(a.Value, b.Value) && reflect.DeepEqual(a.StdDev, b.StdDev) &&
		reflect.DeepEqual(a.Gradient, b.Gradient) && reflect.DeepEqual(a.Warning, b.Warning)
}
