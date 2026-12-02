package conjunction

import (
	"math"
	"testing"
)

func fosterReplay[T Float](t *testing.T, rows int) {
	report := replayRadius(t, "pc_foster", func(e Encounter[T], r T) (T, error) {
		p, err := PcFoster(e, r)
		if err == nil {
			check(t, p >= 0 && p <= 1, p)
			wide := Encounter[float64]{float64(e.Xm), float64(e.Zm), float64(e.Sxx), float64(e.Sxz), float64(e.Szz)}
			reference := must[float64](t)(PcFoster(wide, float64(r)))
			check(t, reference <= 1e-20 || math.Abs(float64(p)-reference) <= 1e-3*reference, p, reference)
		}
		return p, err
	})
	t.Logf("pc_foster: %+v", report)
	check(t, report.Rows == rows && report.ErrorRows == 23, report)
}
func TestPcFosterReplayF64AndProbabilityBounds(t *testing.T) { fosterReplay[float64](t, 41) }
func TestPcFosterReplayF32AndAgreementWithF64(t *testing.T)  { fosterReplay[float32](t, 39) }
func fosterIsotropic(s, miss float64) Encounter[float64] {
	return Encounter[float64]{miss, 0, s * s, 0, s * s}
}

func TestPcFosterZeroMissIsotropicClosedForm(t *testing.T) {
	for _, s := range []float64{0.25, 1, 4} {
		for _, ratio := range []float64{0.1, 1, 3} {
			p := must[float64](t)(PcFoster(fosterIsotropic(s, 0), s*ratio))
			expected := -math.Expm1(-ratio * ratio / 2)
			check(t, math.Abs(p-expected) <= 1e-13*expected, p, expected)
		}
	}
}

func TestPcFosterSmallDiskMatchesDensityLimit(t *testing.T) {
	for _, a := range [][2]float64{{0, 0}, {1, -2}, {3, 0}} {
		e := Encounter[float64]{a[0], a[1], 2, 0.4, 1.5}
		p := must[float64](t)(PcFoster(e, 1e-3))
		small := must[float64](t)(PcSmallRadius(e, 1e-3))
		check(t, math.Abs(p-small) <= 1e-5*small, p, small)
	}
}

func TestPcFosterProbabilityDecreasesWithMissAndIncreasesWithRadius(t *testing.T) {
	previous := must[float64](t)(PcFoster(fosterIsotropic(1, 0), 0.5))
	for _, miss := range []float64{0.5, 1, 2} {
		next := must[float64](t)(PcFoster(fosterIsotropic(1, miss), 0.5))
		check(t, next < previous, next, previous)
		previous = next
	}
	previous = must[float64](t)(PcFoster(fosterIsotropic(1, 1), 0.1))
	for _, r := range []float64{0.5, 1, 2} {
		next := must[float64](t)(PcFoster(fosterIsotropic(1, 1), r))
		check(t, next > previous, next, previous)
		previous = next
	}
}

func TestPcFosterZeroRadiusAndInputCheckOrder(t *testing.T) {
	e := fosterIsotropic(1, 0)
	_, err := PcFoster(e, 0.0)
	requireInput(t, err, "r")
	e.Xm = math.NaN()
	_, err = PcFoster(e, 0.0)
	requireInput(t, err, "xm")
}
