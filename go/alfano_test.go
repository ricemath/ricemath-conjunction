package conjunction

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func must[V any](t *testing.T) func(V, error) V {
	return func(v V, err error) V {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
		return v
	}
}

func check(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func relative[T Float](t *testing.T, a, b, ulps T) {
	t.Helper()
	check(t, isFinite(a) && abs(a-b) <= ulps*epsilon[T]()*abs(b), a, b)
}

func alfanoEvaluate[T Float](name, field string, a []T) (T, error) {
	e := Encounter[T]{a[0], a[1], a[2], a[3], a[4]}
	var p PcMax[T]
	var pair [2]T
	var err error
	switch name {
	case "pc_chan":
		return PcChan(e, a[5])
	case "pc_small_radius_scaled":
		return PcSmallRadiusScaled(e, a[5], a[6])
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
	}
	if field == "pc" {
		return p.Pc, err
	}
	if field == "k" {
		return p.K, err
	}
	if field == "min" || field == "low" {
		return pair[0], err
	}
	return pair[1], err
}

func probabilityReplay[T Float](t *testing.T) {
	t.Helper()
	suffix, counts := ".tsv", []int{97, 56, 290}
	if is32[T]() {
		suffix, counts = "_f32.tsv", []int{95, 56, 273}
	}
	for i, path := range []string{"fixtures/values", "data/pc_dilution", "data/pc_shape"} {
		table, err := fixture.Read("../tests/" + path + suffix)
		check(t, err == nil, err)
		report := replayReport{}
		for _, row := range table.Rows {
			cell := func(col string) string { return row[table.Col(col)] }
			name := cell("function")
			if i == 0 && name != "pc_max_small_radius" && name != "pc_chan" {
				continue
			}
			values, err := fixture.Floats(cell("args"), " ")
			check(t, err == nil, err)
			a := make([]T, len(values))
			for j, v := range values {
				a[j] = T(v)
			}
			y, err := alfanoEvaluate(name, cell("variant"), a)
			report.Rows++
			for _, failure := range checkReplayRow(cell, float64(y), err, name+cell("args"), float64(epsilon[T]()), &report) {
				t.Error(failure)
			}
			if err == nil && name == "pc_dilution_scales" {
				dilutionEndpoints(t, Encounter[T]{a[0], a[1], a[2], a[3], a[4]}, a[5], a[6], 64)
			}
			if err == nil && name == "pc_chan" {
				check(t, y >= 0 && y <= 1, y)
				q := must[float64](t)(alfanoEvaluate(name, cell("variant"), values))
				check(t, q <= 1e-20 || math.Abs(float64(y)-q) <= 1e-3*q, y, q)
			}
		}
		t.Logf("%s%s: %+v", path, suffix, report)
		check(t, report.Rows == counts[i], report)
	}
}
func TestPcChanPcMaxSmallRadiusReplayF64(t *testing.T) { probabilityReplay[float64](t) }
func TestPcChanPcMaxSmallRadiusReplayF32(t *testing.T) { probabilityReplay[float32](t) }
func dilutionEndpoints[T Float](t *testing.T, e Encounter[T], r, threshold, ulps T) [2]T {
	pair := must[[2]T](t)(PcDilutionScales(e, r, threshold))
	m := must[PcMax[T]](t)(PcMaxSmallRadius(e, r))
	check(t, pair[0] <= m.K && pair[1] >= m.K, pair, m)
	for _, k := range pair {
		relative(t, must[T](t)(PcSmallRadiusScaled(e, r, k)), threshold, ulps)
	}
	return pair
}

func alfanoProperties[T Float](t *testing.T) {
	for _, e := range []Encounter[T]{{3, 4, 1, 0, 1}, {2, 1, 4, 1, 2}, {1, -2, 1, -0.5, 2}, {1, 1, 100, 0, 25}, {10, 1, 1, 0.5, 4}} {
		p := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.01)))
		doubled := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.02)))
		check(t, math.Float64bits(float64(doubled.Pc)) == math.Float64bits(float64(4*p.Pc)) && doubled.K == p.K, p, doubled)
		q := must[PcMax[float64]](t)(PcMaxSmallRadius(Encounter[float64]{float64(e.Xm), float64(e.Zm), float64(e.Sxx), float64(e.Sxz), float64(e.Szz)}, 0.01))
		check(t, math.Abs(float64(p.Pc)-q.Pc) <= 1e-4*q.Pc && math.Abs(float64(p.K)-q.K) <= 1e-4*q.K, p, q)
		for _, s := range []T{1, p.K / 2, p.K * 2, 0.25, 1.5, 3, 10} {
			scaled := Encounter[T]{e.Xm, e.Zm, s * s * e.Sxx, s * s * e.Sxz, s * s * e.Szz}
			check(t, must[T](t)(PcSmallRadius(scaled, T(0.01))) <= p.Pc, p, s)
			v := must[PcMax[T]](t)(PcMaxSmallRadius(scaled, T(0.01)))
			relative(t, v.Pc, p.Pc, 64)
			relative(t, v.K, p.K/s, 64)
		}
	}
	e := Encounter[T]{2, 1, 4, 0.5, 2}
	m := must[PcMax[T]](t)(PcMaxSmallRadius(e, T(0.1)))
	relative(t, must[T](t)(PcSmallRadiusScaled(e, T(0.1), T(1))), must[T](t)(PcSmallRadius(e, T(0.1))), 64)
	previous := [2]T{m.K, m.K}
	for _, d := range []T{2, 10, 100, 1000} {
		pair := dilutionEndpoints(t, e, T(0.1), m.Pc/d, 64)
		check(t, pair[0] < previous[0] && pair[1] > previous[1], pair, previous)
		previous = pair
	}
	pair := dilutionEndpoints(t, e, T(0.1), m.Pc, 64)
	check(t, pair == [2]T{m.K, m.K}, pair, m)
	dilutionEndpoints(t, e, T(0.1), m.Pc*(1-epsilon[T]()), 64)
	for _, threshold := range []float64{1e-12, 1e-100, 1e-280} {
		dilutionEndpoints(t, Encounter[float64]{2, 1, 4, 0.5, 2}, 0.1, threshold, 2048)
	}
	for _, threshold := range []float32{1e-12, 1e-25} {
		dilutionEndpoints(t, Encounter[float32]{2, 1, 4, 0.5, 2}, 0.1, threshold, 128)
	}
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
	_, err := PcDilutionScales(e, T(0.1), m.Pc*2)
	check(t, errors.Is(err, ErrNoValue), err)
	for _, f := range []func(Encounter[T], T) (PcMax[T], error){PcMaxSmallRadius[T], PcMaxMajorAxis[T], PcMaxOrientationScale[T]} {
		_, err = f(Encounter[T]{0, 0, 4, 1, 2}, T(0.1))
		check(t, errors.Is(err, ErrNoValue), err)
	}
	_, err = PcDilutionScales(Encounter[T]{0, 0, 4, 1, 2}, T(0.1), T(0.1))
	check(t, errors.Is(err, ErrNoValue), err)
	for _, f := range []func(Encounter[T], T, T) (T, error){PcSmallRadiusScaled[T], func(e Encounter[T], r, k T) (T, error) { p, err := PcDilutionScales(e, r, k); return p[0], err }} {
		_, err = f(Encounter[T]{T(math.NaN()), 1, -1, 0, 2}, 0, 0)
		requireInput(t, err, "xm")
	}
}

func TestPcMaxSmallRadiusPcDilutionScalesPropertiesF64(t *testing.T) { alfanoProperties[float64](t) }

func TestPcMaxSmallRadiusPcDilutionScalesPropertiesF32(t *testing.T) { alfanoProperties[float32](t) }

func TestPcOrientationBoundsMaximaOrder(t *testing.T) {
	for _, axes := range [][2]float64{{4, 1}, {100, 1}, {1, 1}, {9, 8}} {
		for _, rotation := range [][2]float64{{1, 0}, {0.6, 0.8}, {0, 1}} {
			l1, l2, c, s := axes[0], axes[1], rotation[0], rotation[1]
			for _, r := range []float64{1e-3, 0.1} {
				e := Encounter[float64]{0.7, -1.3, l1*c*c + l2*s*s, (l1 - l2) * c * s, l1*s*s + l2*c*c}
				b := must[[2]float64](t)(PcOrientationBounds(e, r))
				p := must[float64](t)(PcSmallRadius(e, r))
				scale := must[PcMax[float64]](t)(PcMaxSmallRadius(e, r))
				major := must[PcMax[float64]](t)(PcMaxMajorAxis(e, r))
				both := must[PcMax[float64]](t)(PcMaxOrientationScale(e, r))
				check(t, b[0] <= p+1e-12*b[1] && p <= b[1]*(1+1e-12) && both.Pc >= scale.Pc*(1-1e-12), b, p, both, scale)
				ratio := 2 * math.Sqrt(l1) / (math.Hypot(e.Xm, e.Zm) * math.Sqrt(math.E))
				relative(t, both.Pc/major.Pc, ratio, 8192)
				check(t, ratio < 1 || both.Pc >= major.Pc*(1-1e-12), both, major)
			}
		}
	}
	for _, e := range []Encounter[float64]{{1, 2, 3, 0, 3}, {0, 0, 4, 1, 2}} {
		b := must[[2]float64](t)(PcOrientationBounds(e, 0.1))
		relative(t, b[0], b[1], 8)
	}
	_, err := PcSmallRadiusScaled(Encounter[float64]{2, 1, 4, 0.5, 2}, math.MaxFloat64, math.Float64frombits(0x0010000000000000))
	check(t, errors.Is(err, ErrNoValue), err)
	_, err = PcSmallRadiusScaled(Encounter[float32]{2, 1, 4, 0.5, 2}, math.MaxFloat32, math.Float32frombits(0x00800000))
	check(t, errors.Is(err, ErrNoValue), err)
}
