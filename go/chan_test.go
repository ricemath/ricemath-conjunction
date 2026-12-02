package conjunction

import (
	"math"
	"testing"
)

func TestPcChanProperties(t *testing.T) {
	e := Encounter[float64]{1, -1, 4, 1, 2}
	s, c := math.Sincos(40 * math.Pi / 180)
	rotated := Encounter[float64]{c*e.Xm - s*e.Zm, s*e.Xm + c*e.Zm, c*c*e.Sxx - 2*s*c*e.Sxz + s*s*e.Szz, s*c*(e.Sxx-e.Szz) + (c*c-s*s)*e.Sxz, s*s*e.Sxx + 2*s*c*e.Sxz + c*c*e.Szz}
	previous := 0.0
	for _, r := range []float64{1e-8, 0.01, 0.1, 0.2, 0.5, 1, 3, 10} {
		p := must[float64](t)(PcChan(e, r))
		check(t, p > previous, p, previous)
		previous = p
		relative(t, must[float64](t)(PcChan(rotated, r)), p, 8192)
		relative(t, must[float64](t)(PcChan(Encounter[float64]{0, 0, 4, 1, 2}, r)), -math.Expm1(-r*r/(2*math.Sqrt(7))), 64)
	}
	previous = must[float64](t)(PcChan(e, 0.5))
	for _, scale := range []float64{2, 3, 4} {
		p := must[float64](t)(PcChan(Encounter[float64]{scale * e.Xm, scale * e.Zm, 4, 1, 2}, 0.5))
		check(t, p < previous, p, previous)
		previous = p
	}
	_, err := PcChan(Encounter[float64]{math.NaN(), -1, 4, 1, 2}, -1)
	requireInput(t, err, "xm")
}
