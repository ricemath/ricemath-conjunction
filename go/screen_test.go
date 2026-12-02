package conjunction

import (
	"errors"
	"io"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func replayScreen[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name       string
		rows, errs int
		f          func(string, string, []T) (T, error)
	}{
		{"apsis_gap", 24, 16, func(_, _ string, a []T) (T, error) { return ApsisGap(a[0], a[1], a[2], a[3]) }},
		{"encounter_duration", 20, 11, func(_, _ string, a []T) (T, error) { return EncounterDuration(a[0], a[1], a[2]) }},
	} {
		if is32[T]() && tc.name == "apsis_gap" {
			tc.errs++
		}
		r := replay(t, tc.name, tc.f)
		t.Logf("%s float32=%v: %+v", tc.name, is32[T](), r)
		if r.Rows != tc.rows || r.ErrorRows != tc.errs {
			t.Fatalf("counts: %+v", r)
		}
	}
}

func TestApsisGapEncounterDurationReplay(t *testing.T) {
	replayScreen[float64](t)
	replayScreen[float32](t)
}

func TestApsisGapSymmetryAndCrossing(t *testing.T) {
	for _, a := range [][4]float64{{1, 0, 2, 0}, {1.5, 0.25, 3, 0.5}, {7, 0.125, 6.5, 0}, {2, 0.5, 2, 0.5}} {
		p, err := ApsisGap(a[0], a[1], a[2], a[3])
		q, err2 := ApsisGap(a[2], a[3], a[0], a[1])
		if err != nil || err2 != nil || math.Float64bits(p) != math.Float64bits(q) {
			t.Fatalf("symmetry: %g %g %v %v", p, q, err, err2)
		}
	}
	p, err := ApsisGap(1.0, 0.1, 1.2, 0.3)
	if err != nil || math.Abs(p+0.2) > 1e-15 {
		t.Fatalf("crossing %g %v", p, err)
	}
}

func TestEncounterDurationLimitsAndScaling(t *testing.T) {
	for _, a := range [][3]float64{{1, 1, 1}, {2, 3, 1}} {
		p, err := EncounterDuration(a[0], a[1], a[2])
		if err != nil || math.Float64bits(p) != 0 {
			t.Fatalf("outside: %g %v", p, err)
		}
	}
	slow, err := EncounterDuration(0.0, 2.0, 4.0)
	fast, err2 := EncounterDuration(0.0, 4.0, 4.0)
	if err != nil || err2 != nil || math.Float64bits(fast) != math.Float64bits(slow/2) {
		t.Fatal("speed scaling")
	}
	previous := math.Inf(1)
	for _, miss := range []float64{0, 0.5, 1.5} {
		p, err := EncounterDuration(miss, 1, 2)
		if err != nil || p >= previous {
			t.Fatalf("miss monotonicity %g %v", p, err)
		}
		previous = p
	}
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
		if !errors.As(err, &input) || input.Name != tc.name {
			t.Fatalf("%s: %v", tc.name, err)
		}
	}
	_, err := EncounterDuration(0.0, 0.0, 1.0)
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != "speed" {
		t.Fatalf("speed: %v", err)
	}
}

func replayEllipsoid[T Float](t *testing.T, name string) {
	t.Helper()
	file, err := os.OpenInRoot("../tests/data", name)
	if err != nil {
		t.Fatal(err)
	}
	data, readErr := io.ReadAll(file)
	if err := errors.Join(readErr, file.Close()); err != nil {
		t.Fatal(err)
	}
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
			if err != nil || len(values) != 9 {
				t.Fatalf("arguments: %v", err)
			}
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
			if len(results) != len(parts)-1 {
				t.Fatal("result count")
			}
			for i, y := range results {
				checkEllipsoidResult(t, parts[i+1], float64(y), gotErr, float64(epsilon[T]()), &report)
			}
		}
		t.Logf("%s %s: %+v", name, cells[0], report)
	}
	if counts[0] < 58 || counts[1] < 58 {
		t.Fatalf("counts %v", counts)
	}
}

func checkEllipsoidResult(t *testing.T, expected string, y float64, err error, eps float64, report *replayReport) {
	t.Helper()
	f := strings.Fields(expected)
	if len(f) != 4 {
		t.Fatal("result fields")
	}
	columns := map[string]string{"error": f[0], "o": f[1], "scale": f[2], "x": f[3], "k": "32"}
	for _, failure := range checkReplayRow(func(key string) string { return columns[key] }, y, err, expected, eps, report) {
		t.Error(failure)
	}
}

func TestEllipsoidEntryExitEllipsoidDurationReplayOracles(t *testing.T) {
	replayEllipsoid[float64](t, "ellipsoid.tsv")
	replayEllipsoid[float32](t, "ellipsoid_f32.tsv")
}

func TestEllipsoidDurationEqualAxesAndFloatAgreement(t *testing.T) {
	for _, radius := range []float32{1, 4, 10000} {
		for _, fraction := range []float32{0, 0.25, 0.75, 1, 1.5} {
			dr, dv, axes := [3]float32{-3 * radius, radius * fraction, 0}, [3]float32{2, 0, 0}, [3]float32{radius, radius, radius}
			narrow, err := EllipsoidDuration(dr, dv, axes)
			sphere, err2 := EncounterDuration(radius*fraction, 2, radius)
			dr64, dv64, axes64 := [3]float64{}, [3]float64{}, [3]float64{}
			for i := range dr {
				dr64[i] = float64(dr[i])
				dv64[i] = float64(dv[i])
				axes64[i] = float64(axes[i])
			}
			wide, err3 := EllipsoidDuration(dr64, dv64, axes64)
			sphere64, err4 := EncounterDuration(float64(radius*fraction), 2, float64(radius))
			bound := 32 * 0x1p-23 * float64(radius)
			if err != nil || err2 != nil || err3 != nil || err4 != nil || math.Abs(wide-sphere64) > 32*0x1p-52*float64(radius) || math.Abs(float64(narrow)-wide) > bound || math.Abs(float64(narrow-sphere)) > bound {
				t.Fatalf("equal axes %g %g", radius, fraction)
			}
			if fraction <= 1 {
				pair, err := EllipsoidEntryExit(dr64, dv64, axes64)
				p32, err2 := EllipsoidEntryExit(dr, dv, axes)
				if err != nil || err2 != nil || math.Abs(pair[1]-pair[0]-wide) > 256*0x1p-52*float64(radius) || math.Abs(float64(p32[1]-p32[0])-float64(narrow)) > bound {
					t.Fatal("entry/exit duration")
				}
			}
		}
	}
}
