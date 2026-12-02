package conjunction

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func geometryState[T Float](a []T) State[T] {
	return State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}
}
func geometryCov[T Float](a []T) Cov3[T] { return Cov3[T]{a[0], a[1], a[2], a[3], a[4], a[5]} }
func geometryField[T Float](names, field string, values []T, err error) (T, error) {
	if err != nil {
		return 0, err
	}
	for i, n := range strings.Fields(names) {
		if n == field {
			return values[i], nil
		}
	}
	return 0, &NoValueError{Reason: "field"}
}

func geometryFrame[T Float](f Frame[T], field string, err error) (T, error) {
	return geometryField("x_x x_y x_z y_x y_y y_z z_x z_y z_z", field, append(append(f.X[:], f.Y[:]...), f.Z[:]...), err)
}

func geometryEncounter[T Float](e Encounter[T], field string, err error) (T, error) {
	return geometryField("xm zm sxx sxz szz", field, []T{e.Xm, e.Zm, e.Sxx, e.Sxz, e.Szz}, err)
}

func geometryEvaluate[T Float](name, field string, a []T) (T, error) {
	s := geometryState(a)
	switch name {
	case "rtn_frame":
		f, err := RtnFrame(s)
		return geometryFrame(f, field, err)
	case "cov_rtn_to_inertial", "cov_inertial_to_rtn":
		f := CovRtnToInertial[T]
		if name == "cov_inertial_to_rtn" {
			f = CovInertialToRtn[T]
		}
		c, err := f(s, geometryCov(a[6:]))
		return geometryField("xx xy xz yy yz zz", field, []T{c.Xx, c.Xy, c.Xz, c.Yy, c.Yz, c.Zz}, err)
	}
	s2 := geometryState(a[6:])
	switch name {
	case "closest_approach":
		v, err := ClosestApproach(s, s2)
		return geometryField("t miss speed", field, []T{v.T, v.Miss, v.Speed}, err)
	case "encounter_frame":
		f, err := EncounterFrame(s, s2)
		return geometryFrame(f, field, err)
	case "relative_state_rtn":
		v, err := RelativeStateRtn(s, s2)
		return geometryField("r_x r_y r_z v_x v_y v_z", field, append(v.R[:], v.V[:]...), err)
	case "miss_vector_rtn":
		v, err := MissVectorRtn(s, s2)
		return geometryField("x y z", field, v[:], err)
	default:
		f := EncounterPlane[T]
		if name == "encounter_plane_rtn" {
			f = EncounterPlaneRtn[T]
		}
		e, err := f(s, s2, geometryCov(a[12:]), geometryCov(a[18:]))
		return geometryEncounter(e, field, err)
	}
}

func geometryReplay[T Float](t *testing.T) {
	t.Helper()
	total := 0
	for _, name := range []string{"closest_approach", "encounter_frame", "encounter_plane"} {
		r := replay(t, name, func(_, field string, a []T) (T, error) { return geometryEvaluate(name, field, a) })
		t.Logf("%s float32=%v: %+v", name, is32[T](), r)
		total += r.Rows
	}
	want := 356
	if is32[T]() {
		want = 351
	}
	if total != want {
		t.Fatalf("rows %d want %d", total, want)
	}
	for _, name := range []string{"rtn", "encounter_rtn"} {
		suffix := ".tsv"
		if is32[T]() {
			suffix = "_f32.tsv"
		}
		table, err := fixture.Read("../tests/data/" + name + suffix)
		if err != nil {
			t.Fatal(err)
		}
		r := replayReport{}
		for _, row := range table.Rows {
			cell := func(key string) string { return row[table.Col(key)] }
			numbers, err := fixture.Floats(cell("args"), " ")
			if err != nil {
				t.Fatal(err)
			}
			a := make([]T, len(numbers))
			for i, v := range numbers {
				a[i] = T(v)
			}
			y, err := geometryEvaluate(cell("function"), cell("variant"), a)
			r.Rows++
			for _, failure := range checkReplayRow(cell, float64(y), err, strings.Join(row, "\t"), float64(epsilon[T]()), &r) {
				t.Error(failure)
			}
			if name == "rtn" && err == nil {
				near, e := geometryEvaluate(cell("function"), cell("variant"), numbers)
				if e != nil {
					t.Fatal(e)
				}
				scale, _, e := fixture.Float(cell("scale"))
				if e != nil {
					t.Fatal(e)
				}
				k, _, e := fixture.Float(cell("k"))
				if e != nil {
					t.Fatal(e)
				}
				if math.Abs(float64(y)-near) > (k*float64(epsilon[T]())+64*float64(epsilon[float64]()))*scale {
					t.Fatal("precision agreement", row)
				}
			}
		}
		want := 698
		if name == "rtn" {
			want = 536
			if is32[T]() {
				want = 508
			}
		}
		if r.Rows != want {
			t.Fatalf("rows %d want %d", r.Rows, want)
		}
		t.Logf("%s%s: %+v", name, suffix, r)
	}
}

func TestClosestApproachEncounterFrameEncounterPlaneRtnReplayF64(t *testing.T) {
	geometryReplay[float64](t)
}

func TestClosestApproachEncounterFrameEncounterPlaneRtnReplayF32(t *testing.T) {
	geometryReplay[float32](t)
}

func geometryNear[T Float](t *testing.T, a, b, tol T) {
	t.Helper()
	if !isFinite(a) || !isFinite(b) || abs(a-b) > tol {
		t.Fatalf("got %g want %g tolerance %g", a, b, tol)
	}
}
func geometryOK(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}
func geometryError(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if name == "" {
		if !errors.Is(err, ErrNoValue) {
			t.Fatalf("want NoValue: %v", err)
		}
		return
	}
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("want InvalidInput:%s: %v", name, err)
	}
}
