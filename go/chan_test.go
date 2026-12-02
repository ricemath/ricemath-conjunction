package conjunction

import (
	"math"
	"testing"
)

func chanReplay[T Float](t *testing.T, count int) {
	t.Helper()
	report := replay[T](t, "pc_chan", func(_, _ string, a []T) (T, error) {
		e := Encounter[T]{a[0], a[1], a[2], a[3], a[4]}
		p, err := PcChan(e, a[5])
		if err == nil {
			check(t, !(p < 0 || p > 1), "probability range", p)
			if is32[T]() {
				q := must[float64](t)(PcChan(Encounter[float64]{float64(e.Xm), float64(e.Zm), float64(e.Sxx), float64(e.Sxz), float64(e.Szz)}, float64(a[5])))
				check(t, !(q > 1e-20 && math.Abs(float64(p)-q) > 1e-3*q), "float agreement", p, q)
			}
		}
		return p, err
	})
	t.Logf("pc_chan: %+v", report)
	check(t, !(report.Rows != count || report.ErrorRows != 23), report)
}
func TestPcChanReplayF64(t *testing.T) { chanReplay[float64](t, 40) }
func TestPcChanReplayF32(t *testing.T) { chanReplay[float32](t, 38) }
func TestPcChanZeroMissClosedForm(t *testing.T) {
	e := Encounter[float64]{0, 0, 4, 1, 2}
	for _, r := range []float64{1e-8, 0.1, 1, 10} {
		p := must[float64](t)(PcChan(e, r))
		want := -math.Expm1(-r * r / (2 * math.Sqrt(7)))
		check(t, !(math.Abs(p-want) > 1e-14*want), p, want)
	}
}

func TestPcChanRotationInvariance(t *testing.T) {
	e := Encounter[float64]{1, -1, 4, 1, 2}
	s, c := math.Sincos(40 * math.Pi / 180)
	rotated := Encounter[float64]{c*e.Xm - s*e.Zm, s*e.Xm + c*e.Zm, c*c*e.Sxx - 2*s*c*e.Sxz + s*s*e.Szz, s*c*(e.Sxx-e.Szz) + (c*c-s*s)*e.Sxz, s*s*e.Sxx + 2*s*c*e.Sxz + c*c*e.Szz}
	for _, r := range []float64{0.01, 0.5, 3} {
		p := must[float64](t)(PcChan(e, r))
		q := must[float64](t)(PcChan(rotated, r))
		check(t, !(math.Abs(q-p) > 1e-12*p), p, q)
	}
}

func TestPcChanRadiusAndMissMonotonicity(t *testing.T) {
	e := Encounter[float64]{1, -1, 4, 1, 2}
	previous := must[float64](t)(PcChan(e, 0.1))
	for _, r := range []float64{0.2, 0.5, 1} {
		p, err := PcChan(e, r)
		check(t, !(err != nil || p <= previous), p, previous, err)
		previous = p
	}
	previous, err = PcChan(e, 0.5)
	check(t, !(err != nil), err)
	for _, scale := range []float64{2, 3, 4} {
		scaled := e
		scaled.Xm, scaled.Zm = scale*e.Xm, scale*e.Zm
		p, err := PcChan(scaled, 0.5)
		check(t, !(err != nil || p >= previous), p, previous, err)
		previous = p
	}
}

func TestPcChanInvalidRadiusAndInputOrder(t *testing.T) {
	e := Encounter[float64]{1, -1, 4, 1, 2}
	_, err := PcChan(e, -1)
	requireInput(t, err, "r")
	e.Xm = math.NaN()
	_, err = PcChan(e, -1)
	requireInput(t, err, "xm")
}
