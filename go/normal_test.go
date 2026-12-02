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
		y, err := map[string]func(T) (T, error){"normal_upper_tail": NormalUpperTail[T], "normal_upper_quantile": NormalUpperQuantile[T], "normal_quantile": NormalQuantile[T]}[name](a)
		report.Rows++
		failures := checkReplayRow(cell, float64(y), err, name+cell("args"), float64(epsilon[T]()), &report)
		check(t, len(failures) == 0, failures)
		if err != nil {
			continue
		}
		counts[name]++
	}
	t.Logf("quantile%s: %+v", suffix, report)
	check(t, report.Rows == want, report)
	for _, name := range []string{"normal_upper_tail", "normal_upper_quantile", "normal_quantile"} {
		check(t, counts[name] >= 25, name, counts)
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

func TestNormalCentredSeriesAndErfcFormsJoin(t *testing.T) {
	s := normalSeries(0.625, 0.125)
	e := (math.Erfc(0.5/math.Sqrt2) - math.Erfc(0.75/math.Sqrt2)) * 0.5
	relative(t, s, e, 16)
}

func TestNormalIntervalNormalCentredInputRules(t *testing.T) {
	for _, a := range []struct {
		f    func(float64, float64) (float64, error)
		x, y float64
		name string
	}{
		{NormalInterval[float64], 1, 0, "hi"},
		{NormalInterval[float64], math.NaN(), math.NaN(), "lo"},
		{NormalInterval[float64], 0, math.NaN(), "hi"},
		{NormalCentred[float64], 1, -1, "half"},
		{NormalCentred[float64], math.Inf(1), 1, "centre"},
		{NormalCentred[float64], math.NaN(), -1, "centre"},
		{NormalCentred[float64], 0, math.Inf(1), "half"},
	} {
		_, err := a.f(a.x, a.y)
		requireInput(t, err, a.name)
	}
	_, err := NormalInterval(float32(math.NaN()), float32(0))
	requireInput(t, err, "lo")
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
