package conjunction

// PcChan sums exp(-x)*x^m/m!*P(m+1,y), where x=d^2/2 and
// y=r^2/(2*sqrt(det(C))), for the Chan equal-area isotropic model.
// Miss and r use L, covariance L^2; the returned probability is dimensionless.
// InvalidInputError checks encounter fields/determinant then positive finite r.
// NoValueError reports nonfinite intermediates/output; NoConvergenceError reports
// exhausted mixture or gamma iteration. Zero miss uses -expm1(-y).
func PcChan[T Float](e Encounter[T], r T) (T, error) {
	if err := checkPcInputs(e, r); err != nil {
		return 0, err
	}
	det := T(e.Sxx*e.Szz) - T(e.Sxz*e.Sxz)
	y, err := finiteValue(r * r / (T(2) * sqrt(det)))
	if err != nil {
		return 0, err
	}
	d := mahalanobis(e)
	x, err := finiteValue(d * d / T(2))
	if err != nil {
		return 0, err
	}
	if x == 0 {
		return finiteValue(-expM1(-y))
	}
	logX, logY := ln(x), ln(y)
	var sum, upper, m T
	for range 1_048_576 {
		shape := m + T(1)
		var gamma T
		if y < m+T(2) {
			gamma, err = chanLowerGamma(shape, y, logY)
			if err != nil {
				return 0, err
			}
		} else {
			upper = upper + exp(-y+T(m*logY)-lnGamma(shape))
			gamma = T(1) - upper
		}
		weight := exp(-x + T(m*logX) - lnGamma(shape))
		term := weight * gamma
		sum = sum + term
		if shape >= T(2)*x && term <= epsilon[T]()*sum/T(2) {
			p, err := finiteValue(sum)
			if err != nil {
				return 0, err
			}
			return fmin(p, T(1)), nil
		}
		m = shape
	}
	return 0, &NoConvergenceError{Reason: "the Chan Poisson mixture"}
}

func chanLowerGamma[T Float](shape, y, logY T) (T, error) {
	term, sum, denominator := T(1), T(1), shape
	for range 100_000 {
		denominator = denominator + T(1)
		term = term * y / denominator
		sum = sum + term
		if term <= epsilon[T]()*sum {
			factor := exp(-y + T(shape*logY) - lnGamma(shape+T(1)))
			return finiteValue(factor * sum)
		}
	}
	return 0, &NoConvergenceError{Reason: "the Chan lower incomplete gamma series"}
}
