//go:build cgo

package conjunctioncgo

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"sync"
	"testing"

	conjunction "github.com/ricemath/ricemath-conjunction-rust/go"
	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

type api struct {
	name         string
	pure, native any
}

func functions[T conjunction.Float](native []any) []api {
	return []api{
		{"closest_approach", conjunction.ClosestApproach[T], native[0]},
		{"encounter_frame", conjunction.EncounterFrame[T], native[1]},
		{"rtn_frame", conjunction.RtnFrame[T], native[2]},
		{"cov_rtn_to_inertial", conjunction.CovRtnToInertial[T], native[3]},
		{"cov_inertial_to_rtn", conjunction.CovInertialToRtn[T], native[4]},
		{"encounter_plane", conjunction.EncounterPlane[T], native[5]},
		{"principal_2d", conjunction.Principal2d[T], native[6]},
		{"mahalanobis_2d", conjunction.Mahalanobis2d[T], native[7]},
		{"pc_small_radius", conjunction.PcSmallRadius[T], native[8]},
		{"normal_interval", conjunction.NormalInterval[T], native[9]},
		{"normal_centred", conjunction.NormalCentred[T], native[10]},
		{"pc_foster", conjunction.PcFoster[T], native[11]},
		{"pc_chan", conjunction.PcChan[T], native[12]},
		{"pc_equal_area_square", conjunction.PcEqualAreaSquare[T], native[13]},
		{"pc_max_small_radius", conjunction.PcMaxSmallRadius[T], native[14]},
		{"apsis_gap", conjunction.ApsisGap[T], native[15]},
		{"encounter_duration", conjunction.EncounterDuration[T], native[16]},
	}
}

func apis(single bool) []api {
	if single {
		return functions[float32]([]any{ClosestApproachF32, EncounterFrameF32, RtnFrameF32, CovRtnToInertialF32, CovInertialToRtnF32, EncounterPlaneF32, Principal2dF32, Mahalanobis2dF32, PcSmallRadiusF32, NormalIntervalF32, NormalCentredF32, PcFosterF32, PcChanF32, PcEqualAreaSquareF32, PcMaxSmallRadiusF32, ApsisGapF32, EncounterDurationF32})
	}
	return functions[float64]([]any{ClosestApproach, EncounterFrame, RtnFrame, CovRtnToInertial, CovInertialToRtn, EncounterPlane, Principal2d, Mahalanobis2d, PcSmallRadius, NormalInterval, NormalCentred, PcFoster, PcChan, PcEqualAreaSquare, PcMaxSmallRadius, ApsisGap, EncounterDuration})
}

// fill consumes flattened fixture arguments in declaration order, rounding to the API precision.
func fill(v reflect.Value, a *[]float64) {
	switch {
	case v.Kind() == reflect.Struct:
		for i := 0; i < v.NumField(); i++ {
			fill(v.Field(i), a)
		}
	case v.Kind() == reflect.Array:
		for i := 0; i < v.Len(); i++ {
			fill(v.Index(i), a)
		}
	default:
		v.SetFloat((*a)[0])
		*a = (*a)[1:]
	}
}

func evaluate(f any, a []float64, field string) (float64, error) {
	fn := reflect.ValueOf(f)
	args := make([]reflect.Value, fn.Type().NumIn())
	for i := range args {
		args[i] = reflect.New(fn.Type().In(i)).Elem()
		fill(args[i], &a)
	}
	result := fn.Call(args)
	if !result[1].IsNil() {
		err, _ := result[1].Interface().(error)
		return 0, err
	}
	v := result[0]
	if v.Kind() == reflect.Struct {
		parts := strings.Split(field, "_")
		name := ""
		for _, part := range parts {
			name += strings.ToUpper(part[:1]) + part[1:]
		}
		if len(parts) == 2 && len(parts[0]) == 1 {
			v = v.FieldByName(strings.ToUpper(parts[0])).Index(strings.Index("xyz", parts[1]))
		} else {
			v = v.FieldByName(name)
		}
	}
	return v.Float(), nil
}

func must[T any](t testing.TB, value T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return value
}

func mustTable(t testing.TB, path string) *fixture.Table {
	value, err := fixture.Read("../../tests/" + path)
	return must(t, value, err)
}

func numbers(t testing.TB, cell string) []float64 {
	value, err := fixture.Floats(cell, " ")
	return must(t, value, err)
}

func errorIdentity(err error) string {
	if err == nil {
		return "-"
	}
	var input *conjunction.InvalidInputError
	if errors.As(err, &input) {
		return "InvalidInput:" + input.Name
	}
	if errors.Is(err, conjunction.ErrNoValue) {
		return "NoValue"
	}
	if errors.Is(err, conjunction.ErrNoConvergence) {
		return "NoConvergence"
	}
	return err.Error()
}

func checkRow(t *testing.T, cell func(string) string, f api, eps float64) bool {
	t.Helper()
	a := numbers(t, cell("args"))
	x, xe := evaluate(f.pure, a, cell("variant"))
	y, ye := evaluate(f.native, a, cell("variant"))
	want := cell("error")
	if errorIdentity(xe) != want || errorIdentity(ye) != want {
		t.Errorf("%s %s: want %s; Go %v; cgo %v", f.name, cell("variant"), want, xe, ye)
		return false
	}
	if want != "-" {
		return false
	}
	o := numbers(t, cell("o"))[0]
	bound := numbers(t, cell("k"))[0] * eps * numbers(t, cell("scale"))[0]
	if math.IsNaN(x) || math.IsNaN(y) || math.Abs(x-o) > bound || math.Abs(y-o) > bound || math.Abs(x-y) > 2*bound {
		t.Errorf("%s %s: Go %g cgo %g oracle %g bound %g", f.name, cell("variant"), x, y, o, bound)
	}
	if cell("x") != "-" {
		reference := numbers(t, cell("x"))[0]
		if math.Abs(x-reference) > bound+math.Abs(reference-o) || math.Abs(y-reference) > bound+math.Abs(reference-o) {
			t.Errorf("%s: route X", f.name)
		}
	}
	return math.Float64bits(x) == math.Float64bits(y)
}

func TestFixtureAgreement(t *testing.T) {
	for _, single := range []bool{false, true} {
		path, eps := "fixtures/values.tsv", math.Ldexp(1, -52)
		if single {
			path, eps = "fixtures/values_f32.tsv", math.Ldexp(1, -23)
		}
		seen := make(map[string]int)
		for _, path := range []string{path, "data/rtn" + strings.TrimPrefix(path, "fixtures/values")} {
			table := mustTable(t, path)
			for _, f := range apis(single) {
				rows, equal := 0, 0
				for _, row := range table.Rows {
					cell := func(key string) string { return row[table.Col(key)] }
					if cell("function") != f.name {
						continue
					}
					rows++
					if checkRow(t, cell, f, eps) {
						equal++
					}
				}
				seen[f.name] += rows
				if rows == 0 {
					continue
				}
				t.Logf("%s %s: rows=%d equal bits=%d", path, f.name, rows, equal)
			}
		}
		for _, f := range apis(single) {
			if seen[f.name] == 0 {
				t.Errorf("no rows for %s", f.name)
			}
		}
	}
}

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range 40 {
				a := []float64{float64(i + j + 1), 0, 1}
				if i%2 == 0 {
					a[i%3] = math.NaN()
				}
				for _, single := range []bool{false, true} {
					for _, f := range apis(single) {
						if f.name != "principal_2d" {
							continue
						}
						x, xe := evaluate(f.pure, a, "var_major")
						y, ye := evaluate(f.native, a, "var_major")
						if errorIdentity(xe) != errorIdentity(ye) || (xe == nil && math.Float64bits(x) != math.Float64bits(y)) {
							t.Errorf("worker %d: Go %g %v; cgo %g %v", i, x, xe, y, ye)
						}
					}
				}
			}
		}()
	}
	wg.Wait()
}

var (
	benchmarkApproach  conjunction.Approach[float64]
	benchmarkPrincipal conjunction.Principal2[float64]
)

func benchmark(b *testing.B, name string, native bool) {
	table := mustTable(b, "fixtures/values.tsv")
	var args []float64
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			args = numbers(b, row[table.Col("args")])
			break
		}
	}
	if args == nil {
		b.Fatal("no successful fixture row")
	}
	if name == "principal_2d" {
		f := conjunction.Principal2d[float64]
		if native {
			f = Principal2d
		}
		b.ResetTimer()
		for b.Loop() {
			p, err := f(args[0], args[1], args[2])
			if err != nil {
				b.Fatal(err)
			}
			benchmarkPrincipal = p
		}
		return
	}
	s1 := conjunction.State[float64]{R: [3]float64{args[0], args[1], args[2]}, V: [3]float64{args[3], args[4], args[5]}}
	s2 := conjunction.State[float64]{R: [3]float64{args[6], args[7], args[8]}, V: [3]float64{args[9], args[10], args[11]}}
	f := conjunction.ClosestApproach[float64]
	if native {
		f = ClosestApproach
	}
	b.ResetTimer()
	for b.Loop() {
		p, err := f(s1, s2)
		if err != nil {
			b.Fatal(err)
		}
		benchmarkApproach = p
	}
}

func BenchmarkClosestApproachGo(b *testing.B)  { benchmark(b, "closest_approach", false) }
func BenchmarkClosestApproachCgo(b *testing.B) { benchmark(b, "closest_approach", true) }
func BenchmarkPrincipal2dGo(b *testing.B)      { benchmark(b, "principal_2d", false) }
func BenchmarkPrincipal2dCgo(b *testing.B)     { benchmark(b, "principal_2d", true) }
