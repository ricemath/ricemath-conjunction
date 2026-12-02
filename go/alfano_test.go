package conjunction

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func alfanoEvaluate[T Float](name, field string, a []T) (T, error) {
	e := Encounter[T]{a[0], a[1], a[2], a[3], a[4]}
	var p PcMax[T]
	var pair [2]T
	var err error
	switch name {
	case "pc_max_small_radius":
		p, err = PcMaxSmallRadius(e, a[5])
	case "pc_max_major_axis":
		p, err = PcMaxMajorAxis(e, a[5])
	case "pc_max_orientation_scale":
		p, err = PcMaxOrientationScale(e, a[5])
	case "pc_orientation_bounds":
		pair, err = PcOrientationBounds(e, a[5])
	case "pc_dilution_scales":
		pair, err = PcDilutionScales(e, a[5], a[6])
	case "pc_small_radius_scaled":
		return PcSmallRadiusScaled(e, a[5], a[6])
	default:
		return 0, &NoValueError{Reason: "unknown function"}
	}
	switch field {
	case "pc":
		return p.Pc, err
	case "k":
		return p.K, err
	case "min", "low":
		return pair[0], err
	default:
		return pair[1], err
	}
}

func alfanoReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay[T](t, "pc_max_small_radius", func(_, field string, a []T) (T, error) { return alfanoEvaluate("pc_max_small_radius", field, a) })
	t.Logf("pc_max_small_radius: %+v", r)
	check(t, !(r.Rows != 57 || r.ErrorRows != 25), r)
	dataReplay[T](t, "pc_dilution", 56)
	rows := 290
	if is32[T]() {
		rows = 273
	}
	dataReplay[T](t, "pc_shape", rows)
}

func dataReplay[T Float](t *testing.T, name string, count int) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	table, err := fixture.Read("../tests/data/" + name + suffix)
	check(t, !(err != nil), err)
	report := replayReport{}
	for _, row := range table.Rows {
		cell := func(col string) string { return row[table.Col(col)] }
		values, err := fixture.Floats(cell("args"), " ")
		check(t, !(err != nil), err)
		a := make([]T, len(values))
		for i, v := range values {
			a[i] = T(v)
		}
		y, gotErr := alfanoEvaluate(cell("function"), cell("variant"), a)
		report.Rows++
		for _, failure := range checkReplayRow(cell, float64(y), gotErr, name+" "+cell("args"), float64(epsilon[T]()), &report) {
			t.Error(failure)
		}
		if gotErr == nil && cell("function") == "pc_dilution_scales" {
			dilutionEndpoints(t, Encounter[T]{a[0], a[1], a[2], a[3], a[4]}, a[5], a[6], T(64))
		}
	}
	t.Logf("%s: %+v", name+suffix, report)
	check(t, !(report.Rows != count), "rows %d, want %d", report.Rows, count)
}

func TestPcMaxSmallRadiusReplayF64(t *testing.T) { alfanoReplay[float64](t) }
func TestPcMaxSmallRadiusReplayF32(t *testing.T) { alfanoReplay[float32](t) }

func alfanoSamples[T Float]() []Encounter[T] {
	return []Encounter[T]{{3, 4, 1, 0, 1}, {2, 1, 4, 1, 2}, {1, -2, 1, -0.5, 2}, {1, 1, 100, 0, 25}, {10, 1, 1, 0.5, 4}}
}

func alfanoProperties[T Float](t *testing.T) {
	t.Helper()
	for _, e := range alfanoSamples[T]() {
		p := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.01)))
		doubled := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.02)))
		check(t, !(math.Float64bits(float64(doubled.Pc)) != math.Float64bits(float64(4*p.Pc)) || math.Float64bits(float64(doubled.K)) != math.Float64bits(float64(p.K))), "doubled radius", p, doubled)
		for _, s := range []T{1, p.K / 2, p.K * 2} {
			scaled := e
			scaled.Sxx, scaled.Sxz, scaled.Szz = s*s*e.Sxx, s*s*e.Sxz, s*s*e.Szz
			sample, err := PcSmallRadius(scaled, T(0.01))
			check(t, !(err != nil || sample > p.Pc), "maximum bound", p, sample, err)
		}
		for _, s := range []T{0.25, 1.5, 3, 10} {
			scaled := e
			scaled.Sxx, scaled.Sxz, scaled.Szz = s*s*e.Sxx, s*s*e.Sxz, s*s*e.Szz
			q := must[PcMax[T]](t)(PcMaxSmallRadius(scaled, T(0.01)))
			relative(t, q.Pc, p.Pc, T(64))
			relative(t, q.K, p.K/s, T(64))
		}
		e.Xm, e.Zm = 0, 0
		_, err = PcMaxSmallRadius(e, T(0.01))
		check(t, !(!errors.Is(err, ErrNoValue)), err)
	}
}

func relative[T Float](t *testing.T, got, want, ulps T) {
	t.Helper()
	check(t, !(!isFinite(got) || abs(got-want) > ulps*epsilon[T]()*abs(want)), "got %g want %g (%g eps)", got, want, ulps)
}

func TestPcMaxSmallRadiusPropertiesF64(t *testing.T) { alfanoProperties[float64](t) }
func TestPcMaxSmallRadiusPropertiesF32(t *testing.T) { alfanoProperties[float32](t) }
func TestPcMaxSmallRadiusFloatTypesAgree(t *testing.T) {
	for i, e := range alfanoSamples[float32]() {
		p := must[PcMax[float64]](t)(PcMaxSmallRadius(e, 0.01))
		q := must[PcMax[float64]](t)(PcMaxSmallRadius(alfanoSamples[float64]()[i], 0.01))
		check(t, !(math.Abs(float64(p.Pc)-q.Pc) > 1e-4*q.Pc || math.Abs(float64(p.K)-q.K) > 1e-4*q.K), p, q)
	}
}

func dilutionEndpoints[T Float](t *testing.T, e Encounter[T], r, threshold, ulps T) [2]T {
	t.Helper()
	pair := must[[2]T](t)(PcDilutionScales(e, r, threshold))
	m := must[PcMax[T]](t)(PcMaxSmallRadius(e, r))
	check(t, !(pair[0] > m.K || pair[1] < m.K), "scale order", pair, m)
	for _, k := range pair {
		p := must[T](t)(PcSmallRadiusScaled(e, r, k))
		relative(t, p, threshold, ulps)
	}
	return pair
}

func dilutionProperties[T Float](t *testing.T) {
	t.Helper()
	e := Encounter[T]{2, 1, 4, 0.5, 2}
	m := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.1)))
	p := must[T](t)(PcSmallRadius(e, T(0.1)))
	q := must[T](t)(PcSmallRadiusScaled(e, T(0.1), T(1)))
	relative(t, q, p, T(64))
	previous := [2]T{m.K, m.K}
	for _, d := range []T{2, 10, 100, 1000} {
		pair := dilutionEndpoints(t, e, T(0.1), m.Pc/d, T(64))
		check(t, !(pair[0] >= previous[0] || pair[1] <= previous[1]), "nested intervals")
		previous = pair
	}
	pair := dilutionEndpoints(t, e, T(0.1), m.Pc, T(64))
	check(t, !(math.Float64bits(float64(pair[0])) != math.Float64bits(float64(m.K)) || math.Float64bits(float64(pair[1])) != math.Float64bits(float64(m.K))), "coincident endpoints")
	dilutionEndpoints(t, e, T(0.1), m.Pc*(1-epsilon[T]()), T(64))
}

func dilutionErrors[T Float](t *testing.T) {
	t.Helper()
	e := Encounter[T]{2, 1, 4, 0.5, 2}
	m := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.1)))
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		_, err := PcSmallRadiusScaled(e, T(0.1), bad)
		requireInput(t, err, "k")
		_, err = PcDilutionScales(e, T(0.1), bad)
		requireInput(t, err, "threshold")
		_, err = PcSmallRadiusScaled(e, bad, bad)
		requireInput(t, err, "r")
		_, err = PcDilutionScales(e, bad, bad)
		requireInput(t, err, "r")
	}
	_, err = PcDilutionScales(e, T(0.1), m.Pc*2)
	check(t, !(!errors.Is(err, ErrNoValue)), err)
	e.Xm, e.Zm = 0, 0
	_, err = PcDilutionScales(e, T(0.1), T(0.1))
	check(t, !(!errors.Is(err, ErrNoValue)), err)
	e.Xm = T(math.NaN())
	e.Sxx = -1
	_, err = PcDilutionScales(e, T(0), T(0))
	requireInput(t, err, "xm")
	_, err = PcSmallRadiusScaled(e, T(0), T(0))
	requireInput(t, err, "xm")
}

func TestPcDilutionScalesPropertiesF64(t *testing.T) {
	dilutionProperties[float64](t)
	dilutionErrors[float64](t)
}

func TestPcDilutionScalesPropertiesF32(t *testing.T) {
	dilutionProperties[float32](t)
	dilutionErrors[float32](t)
}

func TestPcDilutionScalesTinyThresholds(t *testing.T) {
	for _, threshold := range []float64{1e-12, 1e-100, 1e-280} {
		dilutionEndpoints(t, Encounter[float64]{2, 1, 4, 0.5, 2}, 0.1, threshold, 2048)
	}
	for _, threshold := range []float32{1e-12, 1e-25} {
		dilutionEndpoints(t, Encounter[float32]{2, 1, 4, 0.5, 2}, 0.1, threshold, 128)
	}
}

func TestPcOrientationBoundsMaximaOrder(t *testing.T) {
	for _, axes := range [][2]float64{{4, 1}, {100, 1}, {1, 1}, {9, 8}} {
		for _, rotation := range [][2]float64{{1, 0}, {0.6, 0.8}, {0, 1}} {
			l1, l2, c, s := axes[0], axes[1], rotation[0], rotation[1]
			e := Encounter[float64]{0.7, -1.3, l1*c*c + l2*s*s, (l1 - l2) * c * s, l1*s*s + l2*c*c}
			for _, r := range []float64{1e-3, 0.1} {
				shapeProperty(t, e, r)
			}
		}
	}
}

func shapeProperty(t *testing.T, e Encounter[float64], r float64) {
	t.Helper()
	b := must[[2]T](t)(PcOrientationBounds(e, r))
	p := must[T](t)(PcSmallRadius(e, r))
	check(t, !(b[0] > p+1e-12*b[1] || p > b[1]*(1+1e-12)), b, p)
	scale := must[PcMax[T]](t)(PcMaxSmallRadius(e, r))
	major := must[PcMax[T]](t)(PcMaxMajorAxis(e, r))
	both := must[PcMax[T]](t)(PcMaxOrientationScale(e, r))
	check(t, !(both.Pc < scale.Pc*(1-1e-12)), both, scale)
	principal := must[Principal2[float64]](t)(Principal2d(e.Sxx, e.Sxz, e.Szz))
	ratio := 2 * math.Sqrt(principal.VarMajor) / (math.Hypot(e.Xm, e.Zm) * math.Sqrt(math.E))
	check(t, !(math.Abs(both.Pc/major.Pc-ratio) > 1e-12*ratio), both, major, ratio)
	check(t, !(ratio >= 1 && both.Pc < major.Pc*(1-1e-12)), "major ordering")
}

func TestPcOrientationBoundsEqualAndZeroMiss(t *testing.T) {
	for _, e := range []Encounter[float64]{{1, 2, 3, 0, 3}, {0, 0, 4, 1, 2}} {
		b := must[[2]T](t)(PcOrientationBounds(e, 0.1))
		relative(t, b[0], b[1], 8.0)
		if e.Xm == 0 {
			for _, f := range []func(Encounter[float64], float64) (PcMax[float64], error){PcMaxMajorAxis[float64], PcMaxOrientationScale[float64]} {
				_, err := f(e, 0.1)
				check(t, !(!errors.Is(err, ErrNoValue)), err)
			}
		}
	}
}

// Given finite inputs whose scaled radius overflows, evaluation reports NoValue.
func TestPcSmallRadiusScaledOverflow(t *testing.T) {
	_, err := PcSmallRadiusScaled(Encounter[float64]{2, 1, 4, 0.5, 2}, math.MaxFloat64, math.Float64frombits(0x0010000000000000))
	check(t, !(!errors.Is(err, ErrNoValue)), err)
	_, err = PcSmallRadiusScaled(Encounter[float32]{2, 1, 4, 0.5, 2}, math.MaxFloat32, math.Float32frombits(0x00800000))
	check(t, !(!errors.Is(err, ErrNoValue)), err)
}

func must[V any](t *testing.T) func(V, error) V {
	t.Helper()
	return func(v V, err error) V {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
}

func check(t *testing.T, ok bool, details ...any) {
	t.Helper()
	if !ok {
		t.Fatal(details...)
	}
}
