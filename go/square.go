package conjunction

import "math"

// PcEqualAreaSquare returns the product of two normal masses over a square
// of side r*sqrt(pi), aligned with covariance principal axes. Pc is dimensionless;
// miss and positive radius use L, covariance L^2. InvalidInputError checks
// encounter fields/determinant, then r; standardized inputs may fail as centre
// or half. NoValueError reports a zero minor deviation or nonfinite result.
func PcEqualAreaSquare[T Float](e Encounter[T], r T) (T, error) {
	if err := checkEncounter(&e); err != nil {
		return 0, err
	}
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	axes, err := Principal2d(e.Sxx, e.Sxz, e.Szz)
	if err != nil {
		return 0, err
	}
	s1, s2 := sqrt(axes.VarMajor), sqrt(axes.VarMinor)
	if s2 == 0 {
		return 0, &NoValueError{Reason: "the minor standard deviation is 0"}
	}
	cosA, sinA := cos(axes.Angle), sin(axes.Angle)
	xp := T(e.Xm*cosA) + T(e.Zm*sinA)
	zp := T(-e.Xm*sinA) + T(e.Zm*cosA)
	a := r * sqrt(T(math.Pi)) * T(0.5)
	major, err := NormalCentred(-xp/s1, a/s1)
	if err != nil {
		return 0, err
	}
	minor, err := NormalCentred(-zp/s2, a/s2)
	if err != nil {
		return 0, err
	}
	return finiteValue(major * minor)
}
