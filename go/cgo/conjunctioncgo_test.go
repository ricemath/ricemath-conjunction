//go:build cgo && ricemath_capi

package conjunctioncgo

import (
	"errors"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"io"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"sync"
	"testing"

	conjunction "ricemath.com/conjunction"
	"ricemath.com/conjunction/internal/fixture"
)

type api struct {
	pure, native any
	rows         int
}

func functions[T conjunction.Float](native []any) map[string]*api {
	return map[string]*api{
		"closest_approach":     {conjunction.ClosestApproach[T], native[0], 0},
		"encounter_frame":      {conjunction.EncounterFrame[T], native[1], 0},
		"rtn_frame":            {conjunction.RtnFrame[T], native[2], 0},
		"cov_rtn_to_inertial":  {conjunction.CovRtnToInertial[T], native[3], 0},
		"cov_inertial_to_rtn":  {conjunction.CovInertialToRtn[T], native[4], 0},
		"encounter_plane":      {conjunction.EncounterPlane[T], native[5], 0},
		"principal_2d":         {conjunction.Principal2d[T], native[6], 0},
		"mahalanobis_2d":       {conjunction.Mahalanobis2d[T], native[7], 0},
		"pc_small_radius":      {conjunction.PcSmallRadius[T], native[8], 0},
		"normal_interval":      {conjunction.NormalInterval[T], native[9], 0},
		"normal_centred":       {conjunction.NormalCentred[T], native[10], 0},
		"pc_foster":            {conjunction.PcFoster[T], native[11], 0},
		"pc_chan":              {conjunction.PcChan[T], native[12], 0},
		"pc_equal_area_square": {conjunction.PcEqualAreaSquare[T], native[13], 0},
		"pc_max_small_radius":  {conjunction.PcMaxSmallRadius[T], native[14], 0},
		"apsis_gap":            {conjunction.ApsisGap[T], native[15], 0},
		"encounter_duration":   {conjunction.EncounterDuration[T], native[16], 0},
	}
}

func apis(single bool) map[string]*api {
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
		err, ok := result[1].Interface().(error)
		if !ok {
			panic("unexpected non-error result")
		}
		return 0, err
	}
	v := result[0]
	if v.Kind() == reflect.Struct {
		// Fixture field spellings match Go fields after removing underscores and case.
		name := strings.ReplaceAll(field, "_", "")
		if len(field) == 3 && field[1] == '_' {
			v = v.FieldByName(strings.ToUpper(name[:1])).Index(strings.Index("xyz", name[1:]))
		} else {
			v = v.FieldByNameFunc(func(s string) bool { return strings.EqualFold(s, name) })
		}
	}
	return v.Float(), nil
}

func must[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

// readTable reads a table of tests/: fixtures come from testdata, other tables from the repository.
func readTable(tb testing.TB, path string) *fixture.Table {
	tb.Helper()
	if name, ok := strings.CutPrefix(path, "fixtures/"); ok {
		return must(fixture.Read("../testdata/fixtures/" + name))
	}
	file, err := os.OpenInRoot(filepath.Join("..", "..", "tests"), filepath.FromSlash(path))
	var data []byte
	if err == nil {
		tb.Cleanup(func() { _ = file.Close() })
		data, err = io.ReadAll(file)
	}
	if err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			tb.Fatalf("tests/%s: missing file of the repository", path)
		}
		tb.Skipf("tests/%s: not in a clone of the repository", path)
	}
	return must(fixture.Parse(data))
}
func numbers(cell string) []float64 { return must(fixture.Floats(cell, " ")) }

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

func TestFixtureAgreement(t *testing.T) {
	for _, single := range []bool{false, true} {
		suffix, eps := ".tsv", math.Ldexp(1, -52)
		if single {
			suffix, eps = "_f32.tsv", math.Ldexp(1, -23)
		}
		remaining, equal, count := apis(single), 0, 0
		for _, path := range []string{"fixtures/values" + suffix, "data/rtn" + suffix} {
			table := readTable(t, path)
			for _, row := range table.Rows {
				cell := func(key string) string { return row[table.Col(key)] }
				f, ok := remaining[cell("function")]
				if !ok {
					continue
				}
				f.rows++
				a := numbers(cell("args"))
				x, xe := evaluate(f.pure, a, cell("variant"))
				y, ye := evaluate(f.native, a, cell("variant"))
				if errorIdentity(xe) != cell("error") || errorIdentity(ye) != cell("error") {
					t.Errorf("%s %v: want %s; Go %v; cgo %v", cell("function"), a, cell("error"), xe, ye)
				} else if xe == nil {
					o := numbers(cell("o"))[0]
					bound := numbers(cell("k"))[0] * eps * numbers(cell("scale"))[0]
					if math.IsNaN(x) || math.IsNaN(y) || math.Abs(x-o) > bound || math.Abs(y-o) > bound || math.Abs(x-y) > 2*bound {
						t.Errorf("%s %v %s: Go %g cgo %g oracle %g bound %g", cell("function"), a, cell("variant"), x, y, o, bound)
					}
					count++
					if math.Float64bits(x) == math.Float64bits(y) {
						equal++
					}
				}
			}
		}
		for name, f := range remaining {
			if f.rows == 0 {
				t.Errorf("no rows for %s", name)
			}
		}
		t.Logf("float32=%t: value rows=%d equal bits=%d", single, count, equal)
	}
}

func TestConcurrentCallDetails(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for _, single := range []bool{false, true} {
				f := apis(single)["principal_2d"]
				for j := range 40 {
					a := []float64{float64(i + j + 1), 0, 1}
					if i%2 == 0 {
						a[i%3] = math.NaN()
					}
					x, xe := evaluate(f.pure, a, "var_major")
					y, ye := evaluate(f.native, a, "var_major")
					if errorIdentity(xe) != errorIdentity(ye) || (xe != nil && ye != nil && xe.Error() != ye.Error()) || (xe == nil && math.Float64bits(x) != math.Float64bits(y)) {
						t.Errorf("worker %d: Go %g %v; cgo %g %v", i, x, xe, y, ye)
					}
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark[A, B, O any](b *testing.B, name string, f func(A, B) (O, error)) {
	table := readTable(b, "fixtures/values.tsv")
	for _, row := range table.Rows {
		if row[table.Col("function")] != name || row[table.Col("error")] != "-" {
			continue
		}
		args := numbers(row[table.Col("args")])
		var a A
		var second B
		fill(reflect.ValueOf(&a).Elem(), &args)
		fill(reflect.ValueOf(&second).Elem(), &args)
		b.ResetTimer()
		for b.Loop() {
			if _, err := f(a, second); err != nil {
				b.Fatal(err)
			}
		}
		return
	}
	b.Fatal("no successful fixture row")
}

func principalBenchmark(b *testing.B, f func(float64, float64, float64) (conjunction.Principal2[float64], error)) {
	benchmark(b, "principal_2d", func(a [3]float64, _ struct{}) (conjunction.Principal2[float64], error) { return f(a[0], a[1], a[2]) })
}

func BenchmarkClosestApproachGo(b *testing.B) {
	benchmark(b, "closest_approach", conjunction.ClosestApproach[float64])
}
func BenchmarkClosestApproachCgo(b *testing.B) { benchmark(b, "closest_approach", ClosestApproach) }
func BenchmarkPrincipal2dGo(b *testing.B)      { principalBenchmark(b, conjunction.Principal2d[float64]) }
func BenchmarkPrincipal2dCgo(b *testing.B)     { principalBenchmark(b, Principal2d) }

// TestExportedFunctions ensures callers receive stable function declarations.
func TestExportedFunctions(t *testing.T) {
	file, err := parser.ParseFile(token.NewFileSet(), "conjunctioncgo.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	functions := make(map[string]bool)
	for _, decl := range file.Decls {
		if f, ok := decl.(*ast.FuncDecl); ok {
			functions[f.Name.Name] = true
		}
	}
	for _, name := range strings.Fields("ClosestApproach EncounterFrame RtnFrame CovRtnToInertial CovInertialToRtn EncounterPlane Principal2d Mahalanobis2d PcSmallRadius NormalInterval NormalCentred PcFoster PcChan PcEqualAreaSquare PcMaxSmallRadius ApsisGap EncounterDuration") {
		for _, suffix := range []string{"", "F32"} {
			if !functions[name+suffix] {
				t.Errorf("%s must be a function declaration", name+suffix)
			}
		}
	}
}

// TestPublicConvergenceDetails uses a real public failure rather than a synthetic status.
func TestPublicConvergenceDetails(t *testing.T) {
	for _, single := range []bool{false, true} {
		t.Run(map[bool]string{false: "f64", true: "f32"}[single], func(t *testing.T) {
			check := func() error {
				var value float64
				var err error
				if single {
					v, e := PcChanF32(conjunction.Encounter[float32]{Xm: 1500, Sxx: 1, Szz: 1}, 0.1)
					value, err = float64(v), e
				} else {
					value, err = PcChan(conjunction.Encounter[float64]{Xm: 1500, Sxx: 1, Szz: 1}, 0.1)
				}
				var failure *conjunction.NoConvergenceError
				if !errors.As(err, &failure) || !errors.Is(err, conjunction.ErrNoConvergence) {
					return fmt.Errorf("expected NoConvergence, got %w", err)
				}
				if failure.Reason != "the Chan Poisson mixture" || math.Float64bits(value) != 0 {
					return fmt.Errorf("unexpected failure output/details: %v, %w", value, failure)
				}
				return nil
			}
			var wg sync.WaitGroup
			for range 8 {
				wg.Add(1)
				go func() {
					defer wg.Done()
					if err := check(); err != nil {
						t.Error(err)
					}
				}()
			}
			wg.Wait()
			if single {
				v, err := PcChanF32(conjunction.Encounter[float32]{Xm: 1, Sxx: 1, Szz: 1}, 0.1)
				if err != nil || !(v > 0 && v < 1) {
					t.Fatalf("recovery: %v, %v", v, err)
				}
			} else {
				v, err := PcChan(conjunction.Encounter[float64]{Xm: 1, Sxx: 1, Szz: 1}, 0.1)
				if err != nil || !(v > 0 && v < 1) {
					t.Fatalf("recovery: %v, %v", v, err)
				}
			}
		})
	}
}
