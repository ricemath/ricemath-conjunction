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

func functions(single bool) []api {
	if single {
		return []api{
			{"closest_approach", conjunction.ClosestApproach[float32], ClosestApproachF32},
			{"encounter_frame", conjunction.EncounterFrame[float32], EncounterFrameF32},
			{"rtn_frame", conjunction.RtnFrame[float32], RtnFrameF32},
			{"cov_rtn_to_inertial", conjunction.CovRtnToInertial[float32], CovRtnToInertialF32},
			{"cov_inertial_to_rtn", conjunction.CovInertialToRtn[float32], CovInertialToRtnF32},
			{"encounter_plane", conjunction.EncounterPlane[float32], EncounterPlaneF32},
			{"principal_2d", conjunction.Principal2d[float32], Principal2dF32},
			{"mahalanobis_2d", conjunction.Mahalanobis2d[float32], Mahalanobis2dF32},
			{"pc_small_radius", conjunction.PcSmallRadius[float32], PcSmallRadiusF32},
			{"normal_interval", conjunction.NormalInterval[float32], NormalIntervalF32},
			{"normal_centred", conjunction.NormalCentred[float32], NormalCentredF32},
			{"pc_foster", conjunction.PcFoster[float32], PcFosterF32},
			{"pc_chan", conjunction.PcChan[float32], PcChanF32},
			{"pc_equal_area_square", conjunction.PcEqualAreaSquare[float32], PcEqualAreaSquareF32},
			{"pc_max_small_radius", conjunction.PcMaxSmallRadius[float32], PcMaxSmallRadiusF32},
			{"apsis_gap", conjunction.ApsisGap[float32], ApsisGapF32},
			{"encounter_duration", conjunction.EncounterDuration[float32], EncounterDurationF32},
		}
	}
	return []api{
		{"closest_approach", conjunction.ClosestApproach[float64], ClosestApproach},
		{"encounter_frame", conjunction.EncounterFrame[float64], EncounterFrame},
		{"rtn_frame", conjunction.RtnFrame[float64], RtnFrame},
		{"cov_rtn_to_inertial", conjunction.CovRtnToInertial[float64], CovRtnToInertial},
		{"cov_inertial_to_rtn", conjunction.CovInertialToRtn[float64], CovInertialToRtn},
		{"encounter_plane", conjunction.EncounterPlane[float64], EncounterPlane},
		{"principal_2d", conjunction.Principal2d[float64], Principal2d},
		{"mahalanobis_2d", conjunction.Mahalanobis2d[float64], Mahalanobis2d},
		{"pc_small_radius", conjunction.PcSmallRadius[float64], PcSmallRadius},
		{"normal_interval", conjunction.NormalInterval[float64], NormalInterval},
		{"normal_centred", conjunction.NormalCentred[float64], NormalCentred},
		{"pc_foster", conjunction.PcFoster[float64], PcFoster},
		{"pc_chan", conjunction.PcChan[float64], PcChan},
		{"pc_equal_area_square", conjunction.PcEqualAreaSquare[float64], PcEqualAreaSquare},
		{"pc_max_small_radius", conjunction.PcMaxSmallRadius[float64], PcMaxSmallRadius},
		{"apsis_gap", conjunction.ApsisGap[float64], ApsisGap},
		{"encounter_duration", conjunction.EncounterDuration[float64], EncounterDuration},
	}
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

func mustTable(t testing.TB, path string) *fixture.Table {
	t.Helper()
	table, err := fixture.Read("../../tests/" + path)
	if err != nil {
		t.Fatal(err)
	}
	return table
}

func numbers(t testing.TB, cell string) []float64 {
	t.Helper()
	a, err := fixture.Floats(cell, " ")
	if err != nil {
		t.Fatal(err)
	}
	return a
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
			for _, f := range functions(single) {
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
		for _, f := range functions(single) {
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
					for _, f := range functions(single) {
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
