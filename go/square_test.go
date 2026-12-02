package conjunction

import (
	"errors"
	"math"
	"testing"
)

func replaySquare[T Float](t *testing.T) {
	t.Helper()
	r := replayRadius(t, "pc_equal_area_square", func(e Encounter[T], radius T) (T, error) {
		p, err := PcEqualAreaSquare(e, radius)
		if err == nil && (!isFinite(p) || p < 0 || p > 1) {
			t.Errorf("probability outside [0,1]: %g", p)
		}
		return p, err
	})
	t.Logf("square float32=%v: %+v", is32[T](), r)
	want := 41
	if is32[T]() {
		want = 39
	}
	if r.Rows != want || r.ErrorRows != 23 {
		t.Fatalf("counts %+v", r)
	}
}

func TestPcEqualAreaSquareReplayAndUnitInterval(t *testing.T) {
	replaySquare[float64](t)
	replaySquare[float32](t)
}

func TestPcEqualAreaSquareDiagonalProduct(t *testing.T) {
	for _, a := range [][5]float64{{0.4, -0.7, 2, 0.5, 0.3}, {0, 1.2, 4, 0.25, 0.1}, {-1.5, 0.2, 9, 1, 1}} {
		e := Encounter[float64]{a[0], a[1], a[2], 0, a[3]}
		half := a[4] * math.Sqrt(math.Pi) * 0.5
		p, err := PcEqualAreaSquare(e, a[4])
		major, err2 := NormalCentred(-a[0]/math.Sqrt(a[2]), half/math.Sqrt(a[2]))
		minor, err3 := NormalCentred(-a[1]/math.Sqrt(a[3]), half/math.Sqrt(a[3]))
		want := major * minor
		if err != nil || err2 != nil || err3 != nil || math.Abs(p-want) > 1e-14*math.Abs(want) {
			t.Fatalf("product %g %g", p, want)
		}
	}
}

func TestPcEqualAreaSquareQuarterTurn(t *testing.T) {
	for _, e := range []Encounter[float64]{{1, -2, 4, -1.5, 2}, {0.3, 0.8, 2, 0, 0.4}} {
		turned := Encounter[float64]{-e.Zm, e.Xm, e.Szz, -e.Sxz, e.Sxx}
		for _, r := range []float64{0.15, 0.7} {
			p, err := PcEqualAreaSquare(e, r)
			q, err2 := PcEqualAreaSquare(turned, r)
			if err != nil || err2 != nil || math.Abs(p-q) > 1e-13*math.Abs(p) {
				t.Fatalf("quarter turn %g %g", p, q)
			}
		}
	}
}

func TestPcEqualAreaSquareRisesWithRadius(t *testing.T) {
	e := Encounter[float64]{0.5, -0.25, 1, 0.2, 0.8}
	previous := 0.0
	for _, r := range []float64{0.05, 0.25, 1} {
		p, err := PcEqualAreaSquare(e, r)
		if err != nil || p <= previous {
			t.Fatalf("radius %g: %g %v", r, p, err)
		}
		previous = p
	}
}

func TestPcEqualAreaSquareNaNRadius(t *testing.T) {
	_, err := PcEqualAreaSquare(Encounter[float64]{0, 0, 1, 0, 1}, math.NaN())
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != "r" {
		t.Fatalf("radius %v", err)
	}
}

func TestPcEqualAreaSquareFloatAgreement(t *testing.T) {
	for _, a := range [][6]float64{{0.3, -0.4, 0.09, -0.05, 0.16, 0.6}, {0, 0, 1, 0, 1, 1}, {0.5, -0.2, 4, 0, 1, 0.4}, {1, -2, 4, -1.5, 2, 0.5}, {0, 0, 1e-4, 0, 1e-4, 1}, {8, 0, 1, 0, 1, 0.5}, {30, 0, 1, 0, 1, 0.01}} {
		p, err := PcEqualAreaSquare(Encounter[float64]{a[0], a[1], a[2], a[3], a[4]}, a[5])
		q, err2 := PcEqualAreaSquare(Encounter[float32]{float32(a[0]), float32(a[1]), float32(a[2]), float32(a[3]), float32(a[4])}, float32(a[5]))
		if err != nil || err2 != nil || (p > 1e-20 && math.Abs(float64(q)-p) > 1e-3*p) {
			t.Fatalf("float agreement %g %g %v %v", p, q, err, err2)
		}
	}
}
