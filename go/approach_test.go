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
	geometryDataReplay[T](t)
}

func geometryDataReplay[T Float](t *testing.T) {
	t.Helper()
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

func geometryCases[T Float]() [][2]State[T] {
	return [][2]State[T]{
		{{[3]T{7000, 0, 0}, [3]T{0, 7.5, 0}}, {[3]T{7000.1, 0.5, -0.2}, [3]T{0, -7.4, 0.3}}},
		{{[3]T{1, 2, 3}, [3]T{1, 0, 0}}, {[3]T{4, -2, 3.5}, [3]T{0, 1, 1}}},
		{{}, {[3]T{2, 1, -1}, [3]T{3, 0.5, 0.25}}},
		{{[3]T{-50, 20, 5}, [3]T{0.25, -0.5, 1}}, {[3]T{-49, 21, 5.5}, [3]T{-0.75, 0.5, -1}}},
	}
}

func geometryAxes[T Float](t *testing.T, f Frame[T]) {
	t.Helper()
	for i, a := range [3][3]T{f.X, f.Y, f.Z} {
		for j, b := range [3][3]T{f.X, f.Y, f.Z} {
			want := T(0)
			if i == j {
				want = 1
			}
			geometryNear(t, dot(a, b), want, 16*epsilon[T]())
		}
	}
	z := cross(f.X, f.Y)
	for i, v := range z {
		geometryNear(t, v, f.Z[i], 16*epsilon[T]())
	}
}

func approachProperties[T Float](t *testing.T) {
	t.Helper()
	for index, pair := range geometryCases[T]() {
		s1, s2 := pair[0], pair[1]
		a, err := ClosestApproach(s1, s2)
		geometryOK(t, err)
		b, err := ClosestApproach(s2, s1)
		geometryOK(t, err)
		if math.Float64bits(float64(a.T)) != math.Float64bits(float64(b.T)) || math.Float64bits(float64(a.Speed)) != math.Float64bits(float64(b.Speed)) {
			t.Fatal("swap bits")
		}
		geometryNear(t, a.Miss, b.Miss, 4*epsilon[T]()*a.Miss)
		f, err := EncounterFrame(s1, s2)
		geometryOK(t, err)
		geometryAxes(t, f)
		dr, dv := sub(s2.R, s1.R), sub(s2.V, s1.V)
		geometryNear(t, dot(dv, f.Y), a.Speed, 16*epsilon[T]()*a.Speed)
		for i, r := range dr {
			m := r + T(a.T*dv[i])
			size := fmax(abs(r)+abs(a.T*dv[i]), a.Miss)
			geometryNear(t, m, a.Miss*f.X[i], 64*epsilon[T]()*size)
		}
		dt := T(1e-3) * (1 + abs(a.T))
		for _, time := range []T{a.T - dt, a.T + dt} {
			v := scale(time, dv)
			for i := range v {
				v[i] += dr[i]
			}
			if norm(v) <= a.Miss {
				t.Fatal("not minimum")
			}
		}
		if index != 1 {
			continue
		}
		near, e := ClosestApproach(geometryCases[float64]()[index][0], geometryCases[float64]()[index][1])
		geometryOK(t, e)
		for i, v := range []T{a.T, a.Miss, a.Speed} {
			want := []float64{near.T, near.Miss, near.Speed}[i]
			geometryNear(t, float64(v), want, 8*float64(epsilon[T]())*math.Abs(want))
		}
	}
	approachFallback[T](t)
}

func approachFallback[T Float](t *testing.T) {
	t.Helper()
	p := geometryCases[T]()[1]
	a, err := ClosestApproach(p[0], p[1])
	geometryOK(t, err)
	for i := range p {
		for j, v := range [3]T{16, -8, 0.5} {
			p[i].R[j] += v
		}
		for j, v := range [3]T{2, 0.25, -4} {
			p[i].V[j] += v
		}
	}
	b, err := ClosestApproach(p[0], p[1])
	geometryOK(t, err)
	if a != b {
		t.Fatal("shift")
	}
	f, err := EncounterFrame(State[T]{}, State[T]{[3]T{0, 0, 5}, [3]T{0, 0, -2}})
	geometryOK(t, err)
	if f.X != [3]T{1, 0, 0} || f.Y != [3]T{0, 0, -1} || f.Z != [3]T{0, 1, 0} {
		t.Fatal("fallback frame", f)
	}
	for _, p := range [][2][3]T{{{0, 0, 1}, {1, 0, 0}}, {{1, 0, 0}, {0, 1, 0}}, {{0.6, 0.8, 0}, {0, 0, 1}}} {
		if fallbackX(p[0]) != p[1] {
			t.Fatal("smallest part")
		}
	}
	_, err = ClosestApproach(p[0], p[0])
	geometryError(t, err, "")
	_, err = EncounterFrame(p[0], p[0])
	geometryError(t, err, "")
}

func TestClosestApproachEncounterFrameProperties(t *testing.T) {
	approachProperties[float64](t)
	approachProperties[float32](t)
}

func rtnProperties[T Float](t *testing.T) {
	t.Helper()
	for _, s := range []State[T]{{[3]T{6778.137, 12.5, -3.25}, [3]T{0.1, 7.6, 1.2}}, {[3]T{1, 0, 0}, [3]T{1, 1e-12, 0}}} {
		f, err := RtnFrame(s)
		geometryOK(t, err)
		geometryAxes(t, f)
		c := Cov3[T]{4, 0.2, -0.1, 2, 0.3, 1}
		d, err := CovRtnToInertial(s, c)
		geometryOK(t, err)
		e, err := CovInertialToRtn(s, d)
		geometryOK(t, err)
		bound := 64 * epsilon[T]() * (c.Xx + c.Yy + c.Zz)
		geometryNear(t, d.Xx+d.Yy+d.Zz, c.Xx+c.Yy+c.Zz, bound)
		for i, v := range []T{e.Xx, e.Xy, e.Xz, e.Yy, e.Yz, e.Zz} {
			geometryNear(t, v, []T{c.Xx, c.Xy, c.Xz, c.Yy, c.Yz, c.Zz}[i], bound)
		}
	}
	a := State[T]{[3]T{7000, 12, 3}, [3]T{1, 7, 1}}
	c := Cov3[T]{4, 0.5, 0, 2, 0.5, 1}
	for i := 1; i <= 40; i++ {
		b := State[T]{[3]T{7001, T(i), 5}, [3]T{-1, 6, 0.5}}
		actual, err := EncounterPlaneRtn(a, b, c, c)
		geometryOK(t, err)
		c1, err := CovRtnToInertial(a, c)
		geometryOK(t, err)
		c2, err := CovRtnToInertial(b, c)
		geometryOK(t, err)
		expected, err := EncounterPlane(a, b, c1, c2)
		geometryOK(t, err)
		if actual != expected {
			t.Fatal("composition")
		}
		m, err := MissVectorRtn(a, b)
		geometryOK(t, err)
		miss, err := ClosestApproach(a, b)
		geometryOK(t, err)
		geometryNear(t, norm(m), miss.Miss, 64*epsilon[T]()*(1+miss.Miss))
	}
	zero, err := RelativeStateRtn(a, a)
	geometryOK(t, err)
	if zero != (State[T]{}) {
		t.Fatal("equal states")
	}
}

func TestCovInertialToRtnCovRtnToInertialEncounterPlaneRtnProperties(t *testing.T) {
	rtnProperties[float64](t)
	rtnProperties[float32](t)
}

func rtnEdges[T Float](t *testing.T) {
	t.Helper()
	a, b := State[T]{[3]T{7000, 0, 0}, [3]T{0, 2, 0}}, State[T]{[3]T{7001, 2, 0}, [3]T{0, 1, 0}}
	c := Cov3[T]{1, 0, 0, 1, 0, 1}
	bad := a
	bad.R[0] = T(math.NaN())
	for i, p := range [][2]State[T]{{bad, bad}, {a, bad}, {{}, bad}} {
		name := "s2"
		if i == 0 {
			name = "s1"
		}
		_, err := RelativeStateRtn(p[0], p[1])
		geometryError(t, err, name)
		_, err = MissVectorRtn(p[0], p[1])
		geometryError(t, err, name)
		_, err = EncounterPlaneRtn(p[0], p[1], c, c)
		geometryError(t, err, name)
	}
	invalid := c
	invalid.Xy = 10
	for i, p := range [][2]Cov3[T]{{invalid, c}, {c, invalid}} {
		name := "c1"
		if i == 1 {
			name = "c2"
		}
		_, err := EncounterPlaneRtn(a, b, p[0], p[1])
		geometryError(t, err, name)
	}
	_, err := RelativeStateRtn(a, State[T]{})
	geometryOK(t, err)
	_, err = MissVectorRtn(a, State[T]{})
	geometryOK(t, err)
	_, err = EncounterPlaneRtn(a, State[T]{}, c, c)
	geometryError(t, err, "")
	largest := math.MaxFloat64
	if is32[T]() {
		largest = math.MaxFloat32
	}
	a.R[0], b.R[0] = T(largest), -T(largest)
	_, err = RelativeStateRtn(a, b)
	geometryError(t, err, "")
	_, err = MissVectorRtn(a, b)
	geometryError(t, err, "")
}

func TestRelativeStateRtnMissVectorRtnEncounterPlaneRtnEdges(t *testing.T) {
	rtnEdges[float64](t)
	rtnEdges[float32](t)
}
