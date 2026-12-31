package conjunction

import (
	"errors"
	"io/fs"
	"math"
	"strings"
	"testing"

	"ricemath.com/conjunction/internal/fixture"
)

func replayScreenAndSquare[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name       string
		rows, errs int
		f          func(string, string, []T) (T, error)
	}{
		{"apsis_gap", 24, 16, func(_, _ string, a []T) (T, error) { return ApsisGap(a[0], a[1], a[2], a[3]) }},
		{"encounter_duration", 20, 11, func(_, _ string, a []T) (T, error) { return EncounterDuration(a[0], a[1], a[2]) }},
		{"pc_equal_area_square", 41, 23, func(_, _ string, a []T) (T, error) {
			p, err := PcEqualAreaSquare(Encounter[T]{a[0], a[1], a[2], a[3], a[4]}, a[5])
			failScreenIf(t, err == nil && (!isFinite(p) || p < 0 || p > 1), "probability outside [0,1]: %g", p)
			return p, err
		}},
	} {
		if is32[T]() && tc.name == "apsis_gap" {
			tc.errs++
		}
		if is32[T]() && tc.name == "pc_equal_area_square" {
			tc.rows -= 2
		}
		r := replay(t, tc.name, tc.f)
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		failScreenIf(t, r.Rows != tc.rows || r.ErrorRows != tc.errs, "counts: %+v", r)
	}
}

func TestApsisGapEncounterDurationPcEqualAreaSquareReplay(t *testing.T) {
	replayScreenAndSquare[float64](t)
	replayScreenAndSquare[float32](t)
}

func TestApsisGapEncounterDurationInvalidInputs(t *testing.T) {
	for _, tc := range []struct {
		a    [4]float64
		name string
	}{
		{[4]float64{0, 1, 0, 1}, "a1"},
		{[4]float64{1, 1, 0, 1}, "e1"},
		{[4]float64{1, 0, 0, 1}, "a2"},
		{[4]float64{1, 0, 2, 1}, "e2"},
		{[4]float64{1, math.NaN(), 2, 0}, "e1"},
		{[4]float64{1, -0.1, 2, 0}, "e1"},
	} {
		_, err := ApsisGap(tc.a[0], tc.a[1], tc.a[2], tc.a[3])
		var input *InvalidInputError
		failScreenIf(t, !errors.As(err, &input) || input.Name != tc.name, "%s: %v", tc.name, err)
	}
	_, err := EncounterDuration(0.0, 0.0, 1.0)
	var input *InvalidInputError
	failScreenIf(t, !errors.As(err, &input) || input.Name != "speed", "speed: %v", err)
}

func replayEllipsoid[T Float](t *testing.T, name string) {
	t.Helper()
	data, err := fs.ReadFile(repoDir(t, "tests/data"), name)
	failScreenIf(t, err != nil, "%s", err)
	counts := [2]int{}
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		cells := strings.Split(line, "\t")
		duration := cells[0] == "ellipsoid_duration"
		report := replayReport{}
		for _, cell := range cells[1:] {
			parts := strings.Split(cell, "|")
			values, err := fixture.Floats(parts[0], " ")
			failScreenIf(t, err != nil || len(values) != 9, "arguments: %v", err)
			var a [9]T
			for i, v := range values {
				a[i] = T(v)
			}
			dr, dv, axes := [3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}, [3]T{a[6], a[7], a[8]}
			pair, gotErr := EllipsoidEntryExit(dr, dv, axes)
			results := pair[:]
			index := 0
			if duration {
				index = 1
				v, e := EllipsoidDuration(dr, dv, axes)
				gotErr = e
				results = []T{v}
			}
			counts[index]++
			report.Rows++
			failScreenIf(t, len(results) != len(parts)-1, "%s", "result count")
			for i, y := range results {
				checkEllipsoidResult(t, parts[i+1], float64(y), gotErr, float64(epsilon[T]()), &report)
			}
		}
		t.Logf("%s %s: %+v", name, cells[0], report)
	}
	failScreenIf(t, counts[0] < 58 || counts[1] < 58, "counts %v", counts)
}

func checkEllipsoidResult(t *testing.T, expected string, y float64, err error, eps float64, report *replayReport) {
	t.Helper()
	f := strings.Fields(expected)
	failScreenIf(t, len(f) != 4, "%s", "result fields")
	columns := map[string]string{"error": f[0], "o": f[1], "scale": f[2], "x": f[3], "k": "32"}
	for _, failure := range checkReplayRow(func(key string) string { return columns[key] }, y, err, expected, eps, report) {
		t.Error(failure)
	}
}

func TestEllipsoidEntryExitEllipsoidDurationReplayOracles(t *testing.T) {
	replayEllipsoid[float64](t, "ellipsoid.tsv")
	replayEllipsoid[float32](t, "ellipsoid_f32.tsv")
}

// A central crossing has duration 2*d/speed at every representable length scale.
func TestEncounterDurationExtremeScales(t *testing.T) {
	checkDurationExtremes[float32](t, []float32{math.SmallestNonzeroFloat32, 0x1p-126, math.MaxFloat32})
	checkDurationExtremes[float64](t, []float64{math.SmallestNonzeroFloat64, 0x1p-1022, math.MaxFloat64})
}

func checkDurationExtremes[T Float](t *testing.T, scales []T) {
	t.Helper()
	for _, d := range scales {
		y, err := EncounterDuration(T(0), d, d)
		if err != nil || math.Float64bits(float64(y)) != math.Float64bits(2) {
			t.Fatalf("d=%g: got %g, %v; want two", d, y, err)
		}
	}
}
