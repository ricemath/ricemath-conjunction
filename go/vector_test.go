package conjunction

import (
	"math"
	"testing"
)

func TestVectorArithmetic(t *testing.T) {
	a, b := [3]float64{1, 2, 3}, [3]float64{4, -5, 6}
	for _, tc := range []struct{ got, want [3]float64 }{
		{sub(a, b), [3]float64{-3, 7, -3}},
		{scale(2, a), [3]float64{2, 4, 6}},
		{div(a, 2), [3]float64{0.5, 1, 1.5}},
		{cross(a, b), [3]float64{27, 6, -13}},
		{cross([3]float64{1, 0, 0}, [3]float64{0, 1, 0}), [3]float64{0, 0, 1}},
	} {
		for i, v := range tc.got {
			failScreenIf(t, math.Float64bits(v) != math.Float64bits(tc.want[i]), "arithmetic: %v != %v", tc.got, tc.want)
		}
	}
	failScreenIf(t, math.Float64bits(dot(a, b)) != math.Float64bits(12), "%s", "dot")
}

func TestVectorNormScales(t *testing.T) {
	failScreenIf(t, math.Float64bits(norm([3]float64{3, 4, 12})) != math.Float64bits(13), "%s", "norm")
	failScreenIf(t, math.Float32bits(norm([3]float32{})) != 0, "%s", "zero")
	failScreenIf(t, math.Abs(norm([3]float64{3e300, 4e300, 0})-5e300) > 4*0x1p-52*5e300, "%s", "big")
	failScreenIf(t, math.Abs(float64(norm([3]float32{3e-30, 0, 4e-30})-float32(5e-30))) > 4*0x1p-23*5e-30, "%s", "small")
	failScreenIf(t, !math.IsNaN(norm([3]float64{math.NaN(), 1, math.Inf(1)})), "%s", "NaN")
	failScreenIf(t, !math.IsInf(norm([3]float64{1, math.Inf(-1), 0}), 1), "%s", "infinity")
}

func failScreenIf(t *testing.T, failed bool, format string, args ...any) {
	t.Helper()
	if failed {
		t.Fatalf(format, args...)
	}
}
