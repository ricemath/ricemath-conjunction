package conjunction

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func d3Cov[T Float](a []T) Cov3[T] { return Cov3[T]{a[0], a[1], a[2], a[3], a[4], a[5]} }

func d3Floats[T Float](t *testing.T, s string) []T {
	t.Helper()
	fields := strings.Fields(s)
	out := make([]T, 0, len(fields))
	for _, f := range fields {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatalf("%q: %v", f, err)
		}
		out = append(out, T(v))
	}
	return out
}

// d3Cell runs one table cell through every entry point and returns the value to compare.
func d3Cell[T Float](t *testing.T, name, cell string, a []T, counts *[2]int) (T, error) {
	t.Helper()
	var got T
	var err error
	switch name {
	case "mahalanobis_3d_tail":
		counts[1]++
		got, err = Mahalanobis3dTail(a[0])
	default:
		counts[0]++
		r1, r2 := [3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}
		c1, c2 := d3Cov(a[6:12]), d3Cov(a[12:18])
		got, err = Mahalanobis3d(r1, r2, c1, c2)
		var out [1]Result3[T]
		if e := Mahalanobis3dBatch([][3]T{r1}, [][3]T{r2}, []Cov3[T]{c1}, []Cov3[T]{c2}, out[:]); e != nil {
			t.Fatal(e)
		}
		if out[0].Value != got || (out[0].Err == nil) != (err == nil) {
			t.Fatalf("batch differs: %s", cell)
		}
		sum := Cov3[T]{c1.Xx + c2.Xx, c1.Xy + c2.Xy, c1.Xz + c2.Xz, c1.Yy + c2.Yy, c1.Yz + c2.Yz, c1.Zz + c2.Zz}
		cv, cerr := Mahalanobis3dCombined([3]T{r2[0] - r1[0], r2[1] - r1[1], r2[2] - r1[2]}, sum)
		if name == "mahalanobis_3d_combined" {
			got, err = cv, cerr
		} else if (cerr == nil) != (err == nil) {
			t.Fatalf("combined differs: %s", cell)
		}
	}
	return got, err
}

// Scenario: the reference tables of tests/data replay with the tolerance of tests/distance3.rs.
func replayDistance3[T Float](t *testing.T, file string) {
	t.Helper()
	eps, tiny := 0x1p-52, 0x1p-1022
	if is32[T]() {
		eps, tiny = 0x1p-23, 0x1p-126
	}
	counts := [2]int{}
	for _, line := range strings.Split(string(repoFile(t, "tests/data/"+file)), "\n") {
		if line == "" || strings.HasPrefix(line, "#") {
			continue
		}
		cells := strings.Split(line, "\t")
		name := cells[0]
		for _, cell := range cells[1:] {
			in, res, _ := strings.Cut(cell, "|")
			a := d3Floats[T](t, in)
			got, err := d3Cell[T](t, name, cell, a, &counts)
			f := strings.Fields(res)
			if f[0] != "-" {
				var in *InvalidInputError
				if err == nil || !errors.As(err, &in) {
					t.Fatalf("%s: want error %s, got %v", cell, f[0], err)
				}
				if name != "mahalanobis_3d_combined" && f[0] != "InvalidInput:"+in.Name {
					t.Fatalf("%s: want %s, got %s", cell, f[0], in.Name)
				}
				continue
			}
			if err != nil {
				t.Fatalf("%s: %v", cell, err)
			}
			o, err := strconv.ParseFloat(f[1], 64)
			if err != nil {
				t.Fatalf("%s: bad oracle value %q: %v", cell, f[1], err)
			}
			scale, err := strconv.ParseFloat(f[2], 64)
			if err != nil {
				t.Fatalf("%s: bad scale %q: %v", cell, f[2], err)
			}
			bound := 64*eps*scale*math.Abs(o) + tiny
			if math.Abs(float64(got)-o) > bound {
				t.Fatalf("%s: got %v want %v", cell, got, o)
			}
		}
	}
	if counts[0] < 100 || counts[1] < 10 {
		t.Fatalf("too few cases: %v", counts)
	}
}

func TestDistance3Replay(t *testing.T) {
	replayDistance3[float64](t, "distance3.tsv")
	replayDistance3[float32](t, "distance3_f32.tsv")
}

func TestDistance3InvalidInput(t *testing.T) {
	id := Cov3[float64]{1, 0, 0, 1, 0, 1}
	_, err := Mahalanobis3d([3]float64{math.NaN(), 0, 0}, [3]float64{}, id, id)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "r1" {
		t.Fatalf("r1: %v", err)
	}
	_, err = Mahalanobis3d([3]float64{}, [3]float64{1, 2, 3}, Cov3[float64]{}, Cov3[float64]{})
	if !errors.As(err, &in) || in.Name != "c2" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("c2: %v", err)
	}
	if _, err = Mahalanobis3dTail(-1.0); !errors.As(err, &in) || in.Name != "d" {
		t.Fatalf("d: %v", err)
	}
	var out [1]Result3[float64]
	var be *BatchError
	if err = Mahalanobis3dBatch([][3]float64{{}}, nil, []Cov3[float64]{id}, []Cov3[float64]{id}, out[:]); !errors.As(err, &be) || be.Argument != "r2" {
		t.Fatalf("batch: %v", err)
	}
}

func TestDistance3Checks(t *testing.T) {
	id := Cov3[float64]{1, 0, 0, 1, 0, 1}
	d, err := Mahalanobis3d([3]float64{}, [3]float64{3, 4, 0}, id, id)
	if err != nil || math.Abs(d-5/math.Sqrt2) > 1e-15 {
		t.Fatalf("%v %v", d, err)
	}
	p, err := Mahalanobis3dTail(2.0)
	if err != nil || math.Abs(p-0.261464129949111) > 1e-14 {
		t.Fatalf("%v %v", p, err)
	}
}
