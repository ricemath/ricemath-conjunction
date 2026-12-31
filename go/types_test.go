package conjunction

import (
	"errors"
	"math"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/conjunction/internal/fixture"
)

func TestStateTypesArePlainData(t *testing.T) {
	assertCopy(t, State[float64]{R: [3]float64{1, 0, 0}, V: [3]float64{0, 1, 0}})
	assertCopy(t, Cov3[float32]{Xx: 1, Yy: 1, Zz: 1})
	assertCopy(t, Approach[float64]{T: 1, Miss: 2, Speed: 3})
	assertCopy(t, Frame[float64]{X: [3]float64{1, 0, 0}, Y: [3]float64{0, 1, 0}, Z: [3]float64{0, 0, 1}})
	assertCopy(t, Encounter[float64]{Xm: 1, Sxx: 1, Szz: 1})
	assertCopy(t, Principal2[float64]{VarMajor: 2, VarMinor: 1})
	assertCopy(t, PcMax[float32]{Pc: 0.1, K: 2})
}

func assertCopy[T comparable](t *testing.T, original T) {
	t.Helper()
	copied := original
	if copied != original {
		t.Fatal("copy differs")
	}
	var zero T
	copied = zero
	if original == zero {
		t.Fatal("original changed with copy")
	}
}

func TestStateFloatHelpers(t *testing.T) {
	testFloatHelpers[float32](t)
	testFloatHelpers[float64](t)
	type named32 float32
	if !is32[named32]() || is32[float64]() || epsilon[float32]() != 0x1p-23 || epsilon[float64]() != 0x1p-52 {
		t.Fatal("precision")
	}
	if fromF64[float32](1.0+0x1p-24) != 1 {
		t.Fatal("conversion must round a variable")
	}
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	unary := []struct {
		f       func(T) T
		x, want T
	}{
		{abs[T], -2.5, 2.5},
		{round[T], 2.5, 3},
		{sqrt[T], 9, 3},
		{cbrt[T], 27, 3},
		{exp[T], 0, 1},
		{expM1[T], 0, 0},
		{ln[T], 1, 0},
		{ln1p[T], 0, 0},
		{sin[T], 0, 0},
		{cos[T], 0, 1},
		{tan[T], 0, 0},
		{asin[T], 0, 0},
		{acos[T], 1, 0},
		{atan[T], 0, 0},
		{sinh[T], 0, 0},
		{cosh[T], 0, 1},
		{tanh[T], 0, 0},
		{asinh[T], 0, 0},
		{atanh[T], 0, 0},
		{erf[T], 0, 0},
		{erfc[T], 0, 1},
		{lnGamma[T], 1, 0},
	}
	for i, tc := range unary {
		if tc.f(tc.x) != tc.want {
			t.Fatalf("wrapper %d", i)
		}
	}
	nan, negzero := T(math.NaN()), T(math.Copysign(0, -1))
	if fmin(nan, T(2)) != 2 || fmax(nan, T(2)) != 2 || !isNaN(fmin(T(2), nan)) || !isNaN(fmax(T(2), nan)) {
		t.Fatal("NaN ordering")
	}
	if !math.Signbit(float64(fmin(T(0), negzero))) || math.Signbit(float64(fmax(negzero, T(0)))) {
		t.Fatal("equal operands choose second")
	}
	if math.Signbit(float64(abs(negzero))) || !math.Signbit(float64(round(T(-0.4)))) {
		t.Fatal("zero sign")
	}
	if hypot(T(3), T(4)) != 5 || copysign(T(2), T(-1)) != -2 || atan2(T(1), T(0)) != fromF64[T](math.Pi/2) {
		t.Fatal("binary wrappers")
	}
	if !isFinite(T(1)) || isFinite(nan) || isFinite(T(math.Inf(1))) {
		t.Fatal("finite flag")
	}
	if abs(lnGamma(T(3))-fromF64[T](math.Ln2)) > 4*epsilon[T]() {
		t.Fatal("gamma")
	}
}

func requireInvalid(t *testing.T, err error, name, reason string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &invalid) || invalid.Name != name || invalid.Reason != reason {
		t.Fatalf("got %v; want %s: %s", err, name, reason)
	}
}

func TestEncounterChecks(t *testing.T) {
	testChecks[float32](t)
	testChecks[float64](t)
}

func testChecks[T Float](t *testing.T) {
	t.Helper()
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		requireInvalid(t, checkFinite("m", bad), "m", "must be finite")
	}
	for _, bad := range []T{0, -1, T(math.NaN()), T(math.Inf(1))} {
		requireInvalid(t, checkPositive("r", bad), "r", "must be finite and greater than 0")
	}
	for _, bad := range []T{-1, T(math.NaN()), T(math.Inf(1))} {
		requireInvalid(t, checkNonNegative("d", bad), "d", "must be finite and at least 0")
	}
	if checkFinite("m", T(-1)) != nil || checkPositive("r", T(1)) != nil || checkNonNegative("d", T(0)) != nil {
		t.Fatal("valid scalar")
	}
	s := State[T]{R: [3]T{1, 2, 3}, V: [3]T{0, 1, 0}}
	if checkState("s1", &s) != nil {
		t.Fatal("valid state")
	}
	for i := range 6 {
		bad := s
		if i < 3 {
			bad.R[i] = T(math.NaN())
		} else {
			bad.V[i-3] = T(math.NaN())
		}
		requireInvalid(t, checkState("s2", &bad), "s2", "must be finite")
	}
	e := Encounter[T]{Xm: 1, Sxx: 1, Sxz: 0.5, Szz: 1}
	if checkEncounter(&e) != nil {
		t.Fatal("valid encounter")
	}
	fields := []*T{&e.Xm, &e.Zm, &e.Sxx, &e.Sxz, &e.Szz}
	names := []string{"xm", "zm", "sxx", "sxz", "szz"}
	for i := len(fields) - 1; i >= 0; i-- {
		*fields[i] = T(math.NaN())
		reason := "must be finite"
		if i == 2 || i == 4 {
			reason += " and greater than 0"
		}
		requireInvalid(t, checkEncounter(&e), names[i], reason)
	}
	for _, cross := range []T{1, 2, -1} {
		singular := Encounter[T]{Sxx: 1, Sxz: cross, Szz: 1}
		requireInvalid(t, checkEncounter(&singular), "sxz", "the covariance must be positive definite")
	}
}

func TestStateEncounterFixtureReplay(t *testing.T) {
	replayChecks[float64](t, "values.tsv")
	replayChecks[float32](t, "values_f32.tsv")
}

func replayChecks[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read(filepath.Join("testdata", "fixtures", name))
	if err != nil {
		t.Fatal(err)
	}
	checked := 0
	for _, row := range table.Rows {
		fn := row[table.Col("function")]
		if fn != "closest_approach" && fn != "pc_small_radius" {
			continue
		}
		args, err := fixture.Floats(row[table.Col("args")], " ")
		if err != nil {
			t.Fatal(err)
		}
		var got error
		if fn == "closest_approach" {
			s1 := State[T]{R: [3]T{T(args[0]), T(args[1]), T(args[2])}, V: [3]T{T(args[3]), T(args[4]), T(args[5])}}
			s2 := State[T]{R: [3]T{T(args[6]), T(args[7]), T(args[8])}, V: [3]T{T(args[9]), T(args[10]), T(args[11])}}
			got = checkState("s1", &s1)
			if got == nil {
				got = checkState("s2", &s2)
			}
		} else {
			e := Encounter[T]{Xm: T(args[0]), Zm: T(args[1]), Sxx: T(args[2]), Sxz: T(args[3]), Szz: T(args[4])}
			got = checkEncounter(&e)
			if got == nil {
				got = checkPositive("r", T(args[5]))
			}
		}
		want := row[table.Col("error")]
		var invalid *InvalidInputError
		if strings.HasPrefix(want, "InvalidInput:") {
			if !errors.As(got, &invalid) || "InvalidInput:"+invalid.Name != want {
				t.Fatalf("%s %v: got %v, want %s", fn, args, got, want)
			}
		} else if got != nil {
			t.Fatalf("%s: %v", fn, got)
		}
		checked++
	}
	if checked == 0 {
		t.Fatal("no rows replayed")
	}
	t.Logf("%s: %d input-validation rows replayed", name, checked)
}

// TestAllPublicRecordsBothPrecisions covers every C5 field in each caller type.
func TestAllPublicRecordsBothPrecisions(t *testing.T) {
	t.Run("float32", testAllPublicRecords[float32])
	t.Run("float64", testAllPublicRecords[float64])
}

func testAllPublicRecords[T Float](t *testing.T) {
	t.Helper()
	assertCopy(t, State[T]{R: [3]T{1, 2, 3}, V: [3]T{4, 5, 6}})
	assertCopy(t, Cov3[T]{Xx: T(1), Xy: T(2), Xz: T(3), Yy: T(4), Yz: T(5), Zz: T(6)})
	assertCopy(t, Approach[T]{T: T(1), Miss: T(2), Speed: T(3)})
	assertCopy(t, Frame[T]{X: [3]T{1, 2, 3}, Y: [3]T{4, 5, 6}, Z: [3]T{7, 8, 9}})
	assertCopy(t, Encounter[T]{Xm: T(1), Zm: T(2), Sxx: T(3), Sxz: T(4), Szz: T(5)})
	assertCopy(t, Principal2[T]{VarMajor: T(1), VarMinor: T(2), Angle: T(3)})
	assertCopy(t, PcMax[T]{Pc: T(1), K: T(2)})
}
