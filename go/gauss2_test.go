package conjunction

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func replayGauss2[T Float](t *testing.T, smallRows int) {
	t.Helper()
	reports := []replayReport{replayPrincipal(t, Principal2d[T]), replayEncounter(t, "mahalanobis_2d", Mahalanobis2d[T]), replayRadius(t, "pc_small_radius", PcSmallRadius[T])}
	for i, want := range [][2]int{{58, 10}, {37, 19}, {smallRows, 23}} {
		t.Logf("replay %d: %+v", i, reports[i])
		if r := reports[i]; r.Rows != want[0] || r.ErrorRows != want[1] {
			t.Errorf("report %+v, want %v", r, want)
		}
	}
}

func TestGauss2ReplayF64(t *testing.T) { replayGauss2[float64](t, 40) }
func TestGauss2ReplayF32(t *testing.T) { replayGauss2[float32](t, 38) }

func requireValue[T Float](t *testing.T, v T, err error) T {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func TestPrincipal2dEigenvaluesAndRotation(t *testing.T) {
	for _, a := range [][3]float64{{3, 1, 2}, {0.25, -0.009, 4e-4}, {1, 0.5, 1}, {2, -1, 0.75}, {5, 1e-3, 5}} {
		p, err := Principal2d(a[0], a[1], a[2])
		if err != nil {
			t.Fatal(err)
		}
		tol := 16 * float64(epsilon[float64]()) * (a[0] + a[2])
		c, s := math.Cos(p.Angle), math.Sin(p.Angle)
		off := (a[2]-a[0])*c*s + a[1]*(c*c-s*s)
		det := a[0]*a[2] - a[1]*a[1]
		if math.Abs(p.VarMajor+p.VarMinor-(a[0]+a[2])) > tol || math.Abs(p.VarMajor*p.VarMinor-det) > tol*(a[0]+a[2]) || math.Abs(off) > tol || p.VarMajor < p.VarMinor || p.VarMinor < 0 || p.Angle <= -math.Pi/2 || p.Angle > math.Pi/2 {
			t.Fatalf("matrix %v: %+v, off %g", a, p, off)
		}
	}
}

func TestMahalanobis2dPcSmallRadiusScalingRules(t *testing.T) {
	e := Encounter[float64]{0.3, -0.4, 0.09, -0.05, 0.16}
	scaled := e
	scaled.Sxx, scaled.Sxz, scaled.Szz = 4*e.Sxx, 4*e.Sxz, 4*e.Szz
	d, err := Mahalanobis2d(e)
	d = requireValue(t, d, err)
	d2, err := Mahalanobis2d(scaled)
	d2 = requireValue(t, d2, err)
	if math.Abs(d-2*d2) > 8*epsilon[float64]()*d {
		t.Fatal("distance scaling")
	}
	p, err := PcSmallRadius(e, 0.01)
	p = requireValue(t, p, err)
	p2, err := PcSmallRadius(e, 0.02)
	p2 = requireValue(t, p2, err)
	if math.Float64bits(4*p) != math.Float64bits(p2) {
		t.Fatal("radius scaling")
	}
	e.Xm, e.Zm, scaled.Xm, scaled.Zm = 0, 0, 0, 0
	a, err := PcSmallRadius(e, 0.01)
	a = requireValue(t, a, err)
	b, err := PcSmallRadius(scaled, 0.01)
	b = requireValue(t, b, err)
	if math.Abs(a-4*b) > 8*epsilon[float64]()*a {
		t.Fatal("covariance scaling")
	}
}

func TestMahalanobis2dSymmetryAndF32(t *testing.T) {
	e := Encounter[float64]{1, -2, 4, -1.5, 2}
	minus := e
	minus.Xm, minus.Zm = -1, 2
	a, err := Mahalanobis2d(e)
	a = requireValue(t, a, err)
	b, err := Mahalanobis2d(minus)
	b = requireValue(t, b, err)
	if math.Float64bits(a) != math.Float64bits(b) {
		t.Fatal("symmetry")
	}
	c, err := Mahalanobis2d(Encounter[float32]{1, -2, 4, -1.5, 2})
	c = requireValue(t, c, err)
	if math.Abs(float64(c)-a) > 8*float64(epsilon[float32]())*a {
		t.Fatal("f32 agreement")
	}
}

func TestPrincipal2dRules(t *testing.T) {
	p, err := Principal2d[float64](1, 0, 2)
	if err != nil || math.Float64bits(p.Angle) != math.Float64bits(math.Pi/2) {
		t.Fatalf("%+v: %v", p, err)
	}
	z, err := Principal2d[float32](0, 0, 0)
	if err != nil || math.Float32bits(z.VarMajor)|math.Float32bits(z.VarMinor)|math.Float32bits(z.Angle) != 0 {
		t.Fatalf("%+v: %v", z, err)
	}
	for _, tc := range []struct {
		a    [3]float64
		name string
	}{{[3]float64{1, 2, 1}, "sxy"}, {[3]float64{-1, 0, 1}, "sxx"}} {
		_, err := Principal2d(tc.a[0], tc.a[1], tc.a[2])
		requireInput(t, err, tc.name)
	}
}

func requireInput(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.As(err, &input) || input.Name != name {
		t.Fatalf("expected InvalidInput:%s, got %v", name, err)
	}
}

func TestMahalanobis2dPcSmallRadiusCheckInputs(t *testing.T) {
	e := Encounter[float64]{1, 0, 1, 1, 1}
	_, err := Mahalanobis2d(e)
	requireInput(t, err, "sxz")
	e.Sxz = 0
	_, err = PcSmallRadius(e, 0)
	requireInput(t, err, "r")
}

type replayCapture struct{ messages []string }

func (*replayCapture) Helper() {}
func (c *replayCapture) Errorf(format string, args ...any) {
	c.messages = append(c.messages, fmt.Sprintf(format, args...))
}

func TestReplayRejectsPerturbedPrincipal2d(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		capture := &replayCapture{}
		replayPrincipal(capture, func(a, b, c float64) (Principal2[float64], error) {
			p, err := Principal2d(a, b, c)
			p.VarMajor *= factor
			p.VarMinor *= factor
			p.Angle *= factor
			return p, err
		})
		if len(capture.messages) != 1 || !strings.HasPrefix(capture.messages[0], "failed rows") || !strings.Contains(capture.messages[0], "route O") {
			t.Fatalf("mutation %g not rejected: %v", factor, capture.messages)
		}
		t.Logf("mutation factor %.17g rejected", factor)
	}
	capture := &replayCapture{}
	replay[float64](capture, "absent", func(_, _ string, _ []float64) (float64, error) { return 0, nil })
	if len(capture.messages) != 1 || !strings.Contains(capture.messages[0], "no rows") {
		t.Fatal("missing function accepted")
	}
}
