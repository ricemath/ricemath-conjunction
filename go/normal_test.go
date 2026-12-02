package conjunction

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func normalReplay[T Float](t *testing.T, intervalRows int) {
	for i, f := range []func(T, T) (T, error){NormalInterval[T], NormalCentred[T]} {
		name := []string{"normal_interval", "normal_centred"}[i]
		report := replay(t, name, func(_, _ string, a []T) (T, error) { return f(a[0], a[1]) })
		t.Logf("%s: %+v", name, report)
		want := [][2]int{{intervalRows, 4}, {19, 6}}[i]
		check(t, report.Rows == want[0] && report.ErrorRows == want[1], report, want)
	}
}
func TestNormalIntervalNormalCentredReplayF64(t *testing.T) { normalReplay[float64](t, 24) }
func TestNormalIntervalNormalCentredReplayF32(t *testing.T) { normalReplay[float32](t, 23) }

func quantileEvaluate[T Float](name string, a T) (T, error) {
	switch name {
	case "normal_upper_tail":
		return NormalUpperTail(a)
	case "normal_upper_quantile":
		return NormalUpperQuantile(a)
	default:
		return NormalQuantile(a)
	}
}

func quantileReplay[T Float](t *testing.T) {
	suffix, want := ".tsv", 112
	if is32[T]() {
		suffix, want = "_f32.tsv", 106
	}
	table, err := fixture.Read("../tests/data/quantile" + suffix)
	check(t, err == nil, err)
	report := replayReport{}
	counts := map[string]int{}
	for _, row := range table.Rows {
		cell := func(col string) string { return row[table.Col(col)] }
		name := cell("function")
		values, err := fixture.Floats(cell("args"), " ")
		check(t, err == nil, err)
		a := T(values[0])
		y, err := quantileEvaluate(name, a)
		report.Rows++
		failures := checkReplayRow(cell, float64(y), err, name+cell("args"), float64(epsilon[T]()), &report)
		check(t, len(failures) == 0, failures)
		if err != nil {
			continue
		}
		counts[name]++
		quantileProperties(t, name, a, y, values[0], cell)
	}
	t.Logf("quantile%s: %+v", suffix, report)
	check(t, report.Rows == want, report)
	for _, name := range []string{"normal_upper_tail", "normal_upper_quantile", "normal_quantile"} {
		check(t, counts[name] >= 25, name, counts)
	}
}

func quantileProperties[T Float](t *testing.T, name string, a, y T, input float64, cell func(string) string) {
	scale, _, parseErr := fixture.Float(cell("scale"))
	check(t, parseErr == nil, parseErr)
	k, _, parseErr := fixture.Float(cell("k"))
	check(t, parseErr == nil, parseErr)
	near := must[float64](t)(quantileEvaluate(name, input))
	rounding := math.SmallestNonzeroFloat64 * 0.5
	if is32[T]() {
		rounding = float64(math.SmallestNonzeroFloat32) * 0.5
	}
	bound := k * float64(epsilon[T]()) * scale
	check(t, math.Abs(float64(y)-near) <= bound+rounding+64*0x1p-52*scale, y, near)
	if name != "normal_upper_tail" {
		var roundtrip T
		if name == "normal_quantile" {
			roundtrip = must[T](t)(NormalInterval(T(math.Inf(-1)), y))
		} else {
			roundtrip = must[T](t)(NormalUpperTail(y))
		}
		density := math.Exp(-float64(y)*float64(y)/2) / math.Sqrt(2*math.Pi)
		bound := 64 * float64(epsilon[T]()) * (float64(a) + math.Abs(float64(y))*density)
		check(t, math.Abs(float64(roundtrip)-float64(a)) <= bound, name, a, y, roundtrip, bound)
	}
}

func TestNormalUpperTailNormalUpperQuantileNormalQuantileReplayF64(t *testing.T) {
	quantileReplay[float64](t)
}

func TestNormalUpperTailNormalUpperQuantileNormalQuantileReplayF32(t *testing.T) {
	quantileReplay[float32](t)
}

func TestNormalCentredFormAgrees(t *testing.T) {
	for _, a := range [][2]float64{{0.5, 0.25}, {-3, 0.125}, {6, 0.5}, {0, 4}, {20, 1}} {
		relative(t, must[float64](t)(NormalCentred(a[0], a[1])), must[float64](t)(NormalInterval(a[0]-a[1], a[0]+a[1])), 4)
	}
}

func TestNormalIntervalMirrorSymmetry(t *testing.T) {
	for _, a := range [][2]float64{{-1, 1}, {0.3, 0.4}, {5, 6}, {-0.2, 2.5}, {10, 10.01}, {0.5, math.Inf(1)}} {
		p := must[float64](t)(NormalInterval(a[0], a[1]))
		q := must[float64](t)(NormalInterval(-a[1], -a[0]))
		check(t, math.Float64bits(p) == math.Float64bits(q), a, p, q)
	}
}

func TestNormalIntervalMassesAddUp(t *testing.T) {
	for _, a := range [][3]float64{{-1, 0.1, 2}, {0.3, 0.35, 0.4}, {5, 5.5, 6}, {-3, -2.95, 0.1}} {
		x := must[float64](t)(NormalInterval(a[0], a[1]))
		y := must[float64](t)(NormalInterval(a[1], a[2]))
		z := must[float64](t)(NormalInterval(a[0], a[2]))
		relative(t, x+y, z, 8)
	}
	for _, x := range []float64{-2, 0, 0.7, 3} {
		p := must[float64](t)(NormalInterval(math.Inf(-1), x)) + must[float64](t)(NormalInterval(x, math.Inf(1)))
		relative(t, p, 1, 4)
	}
}

func TestNormalCentredSeriesAndErfcFormsJoin(t *testing.T) {
	s := normalSeries(0.625, 0.125)
	e := (math.Erfc(0.5/math.Sqrt2) - math.Erfc(0.75/math.Sqrt2)) * 0.5
	relative(t, s, e, 16)
}

func TestNormalIntervalNormalCentredInputRules(t *testing.T) {
	for _, a := range []struct {
		lo, hi float64
		name   string
	}{{1, 0, "hi"}, {math.NaN(), math.NaN(), "lo"}, {0, math.NaN(), "hi"}} {
		_, err := NormalInterval(a.lo, a.hi)
		requireInput(t, err, a.name)
	}
	_, err := NormalInterval(float32(math.NaN()), float32(0))
	requireInput(t, err, "lo")
	for _, a := range []struct {
		c, h float64
		name string
	}{{1, -1, "half"}, {math.Inf(1), 1, "centre"}, {math.NaN(), -1, "centre"}, {0, math.Inf(1), "half"}} {
		_, err := NormalCentred(a.c, a.h)
		requireInput(t, err, a.name)
	}
	check(t, math.Float32bits(must[float32](t)(NormalInterval(float32(2), float32(2)))) == 0)
	for _, x := range []float64{math.Inf(-1), math.Inf(1)} {
		check(t, math.Float64bits(must[float64](t)(NormalInterval(x, x))) == 0)
	}
}

func normalMidpoint[T Float](t *testing.T) {
	for _, f := range []func(T) (T, error){NormalQuantile[T], NormalUpperQuantile[T]} {
		check(t, math.Float64bits(float64(must[T](t)(f(T(0.5))))) == 0)
	}
}

func TestNormalQuantileNormalUpperQuantileExactMidpoint(t *testing.T) {
	normalMidpoint[float64](t)
	normalMidpoint[float32](t)
}
