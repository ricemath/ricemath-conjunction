package conjunction

import "math"

// PcMaxSmallRadius maximizes r^2*exp(-d^2/(2*k^2))/(2*k^2*sqrt(det(C)))
// at k=d/sqrt(2). Miss and r use L, covariance L^2; Pc and k are dimensionless.
// InvalidInputError checks encounter fields/determinant then positive finite r.
// NoValueError reports zero miss or a nonfinite result. Pc may exceed one.
func PcMaxSmallRadius[T Float](e Encounter[T], r T) (PcMax[T], error) {
	if err := checkPcInputs(e, r); err != nil {
		return PcMax[T]{}, err
	}
	d := mahalanobis(e)
	if d == 0 {
		return PcMax[T]{}, &NoValueError{Reason: "zero miss distance has no maximum"}
	}
	q := r / d
	det := T(e.Sxx*e.Szz) - T(e.Sxz*e.Sxz)
	return pcMaxValue(q*q/(T(math.E)*sqrt(det)), d*T(math.Sqrt2/2))
}

func checkPcInputs[T Float](e Encounter[T], r T) error {
	if err := checkEncounter(&e); err != nil {
		return err
	}
	return checkPositive("r", r)
}

func pcMaxValue[T Float](pc, k T) (PcMax[T], error) {
	p, err := finiteValue(pc)
	if err != nil {
		return PcMax[T]{}, err
	}
	scale, err := finiteValue(k)
	if err != nil {
		return PcMax[T]{}, err
	}
	return PcMax[T]{p, scale}, nil
}

func shapeAxes[T Float](e Encounter[T]) ([3]T, error) {
	p, err := Principal2d(e.Sxx, e.Sxz, e.Szz)
	if err != nil {
		return [3]T{}, err
	}
	s1, s2 := sqrt(p.VarMajor), sqrt(p.VarMinor)
	if s2 == 0 {
		return [3]T{}, &NoValueError{Reason: "a covariance eigenvalue is zero"}
	}
	return [3]T{s1, s2, hypot(e.Xm, e.Zm)}, nil
}

func pcAt[T Float](r, s1, s2, d T) (T, error) {
	return finiteValue((r / s1) * (r / s2) * T(0.5) * exp(-T(d*d)*T(0.5)))
}

// PcOrientationBounds returns min/max r^2*exp(-rho^2/(2*s^2))/(2*s1*s2),
// with s the minor/major deviation. Miss and r use L; covariance uses L^2.
// InvalidInputError checks encounter then positive finite r; NoValueError reports
// a zero eigenvalue or nonfinite result. Dimensionless bounds may exceed one.
func PcOrientationBounds[T Float](e Encounter[T], r T) ([2]T, error) {
	if err := checkPcInputs(e, r); err != nil {
		return [2]T{}, err
	}
	axes, err := shapeAxes(e)
	if err != nil {
		return [2]T{}, err
	}
	s1, s2, rho := axes[0], axes[1], axes[2]
	lo, err := pcAt(r, s1, s2, rho/s2)
	if err != nil {
		return [2]T{}, err
	}
	hi, err := pcAt(r, s1, s2, rho/s1)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{lo, hi}, nil
}

// PcMaxMajorAxis returns Pc=(r/rho)*(r/s2)/(2*sqrt(E)), k=rho/s1,
// maximizing over major deviation with minor variance fixed and major axis along miss.
// Miss and r use L, covariance L^2; Pc and k are dimensionless.
// InvalidInputError checks encounter then r; NoValueError reports zero miss,
// zero eigenvalue or nonfinite output. Pc may exceed one.
func PcMaxMajorAxis[T Float](e Encounter[T], r T) (PcMax[T], error) {
	if err := checkPcInputs(e, r); err != nil {
		return PcMax[T]{}, err
	}
	axes, err := shapeAxes(e)
	if err != nil {
		return PcMax[T]{}, err
	}
	s1, s2, rho := axes[0], axes[1], axes[2]
	if rho == 0 {
		return PcMax[T]{}, &NoValueError{Reason: "zero miss distance has no maximum"}
	}
	return pcMaxValue((r/rho)*(r/s2)*T(0.5)/sqrt(T(math.E)), rho/s1)
}

// PcMaxOrientationScale returns Pc=(r/rho)^2*(s1/s2)/E and k=rho/(s1*sqrt(2)),
// maximizing over covariance orientation and scale. Miss/r use L; covariance L^2.
// Pc and k are dimensionless. InvalidInputError checks encounter then r;
// NoValueError reports zero miss/eigenvalue or nonfinite output. Pc may exceed one.
func PcMaxOrientationScale[T Float](e Encounter[T], r T) (PcMax[T], error) {
	if err := checkPcInputs(e, r); err != nil {
		return PcMax[T]{}, err
	}
	axes, err := shapeAxes(e)
	if err != nil {
		return PcMax[T]{}, err
	}
	s1, s2, rho := axes[0], axes[1], axes[2]
	if rho == 0 {
		return PcMax[T]{}, &NoValueError{Reason: "zero miss distance has no maximum"}
	}
	q := r / rho
	return pcMaxValue(q*q*(s1/s2)/T(math.E), rho/s1*T(math.Sqrt2/2))
}

// PcSmallRadiusScaled returns r^2*exp(-d^2/(2*k^2))/(2*k^2*sqrt(det(C))).
// Miss and r use L, covariance L^2; k scales deviations and Pc is dimensionless.
// InvalidInputError checks encounter, positive finite r, then k, in order;
// NoValueError reports nonfinite output. Pc may exceed one.
func PcSmallRadiusScaled[T Float](e Encounter[T], r, k T) (T, error) {
	if err := checkPcInputs(e, r); err != nil {
		return 0, err
	}
	if err := checkPositive("k", k); err != nil {
		return 0, err
	}
	d, q := mahalanobis(e)/k, r/k
	det := T(e.Sxx*e.Szz) - T(e.Sxz*e.Sxz)
	return finiteValue(q * q / (T(2) * sqrt(det)) * exp(-T(d*d)*T(0.5)))
}

// lambertU solves u*exp(-u)=ratio/E on either side of one using Halley steps.
func lambertU[T Float](ratio, logRatio T, lower bool) (T, error) {
	delta, b := T(1)-ratio, ratio/T(math.E)
	var u T
	switch {
	case delta < T(0.5):
		p := sqrt(T(2) * delta)
		if !lower {
			p = -p
		}
		u = T(1) + p + T(p*p)/T(3) + T(11)*p*p*p/T(72)
	case lower:
		l := T(1) - logRatio
		u = l + ln(l)
	default:
		u = b
	}
	for range 32 {
		var f, first, second T
		if u < T(0.5) {
			ex := exp(-u)
			f, first, second = T(u*ex)-b, (T(1)-u)*ex, (u-T(2))*ex
		} else {
			v := u - T(1)
			f, first, second = v-ln1p(v)+logRatio, v/u, T(1)/(u*u)
		}
		step := f / (first - T(T(T(0.5)*f)*second)/first)
		next := u - step
		if abs(step) <= T(4)*epsilon[T]()*u {
			return finiteValue(next)
		}
		u = next
	}
	return 0, &NoConvergenceError{Reason: "Lambert W iteration did not converge"}
}

// PcDilutionScales returns ordered k where PcSmallRadiusScaled equals threshold,
// from u=-W(-threshold/(E*PcMax)), k=kMax/sqrt(u), on both real branches.
// Miss/r use L; covariance L^2; threshold and returned scales are dimensionless.
// InvalidInputError checks encounter, positive finite r, then threshold.
// NoValueError reports zero miss, threshold above maximum or nonfinite result;
// NoConvergenceError reports failed Lambert refinement. Threshold may exceed one.
func PcDilutionScales[T Float](e Encounter[T], r, threshold T) ([2]T, error) {
	if err := checkPcInputs(e, r); err != nil {
		return [2]T{}, err
	}
	if err := checkPositive("threshold", threshold); err != nil {
		return [2]T{}, err
	}
	maximum, err := PcMaxSmallRadius(e, r)
	if err != nil {
		return [2]T{}, err
	}
	if threshold > maximum.Pc {
		return [2]T{}, &NoValueError{Reason: "threshold exceeds maximum probability"}
	}
	if threshold == maximum.Pc {
		return [2]T{maximum.K, maximum.K}, nil
	}
	ratio := threshold / maximum.Pc
	logRatio := ln(ratio)
	if ratio <= 0 {
		logRatio = ln(threshold) - ln(maximum.Pc)
	}
	u, err := lambertU(ratio, logRatio, true)
	if err != nil {
		return [2]T{}, err
	}
	lo := maximum.K / sqrt(u)
	var hi T
	if ratio < epsilon[T]() {
		hi = exp(ln(maximum.K) + T((T(1)-logRatio)*T(0.5)))
	} else {
		u, err = lambertU(ratio, logRatio, false)
		if err != nil {
			return [2]T{}, err
		}
		hi = maximum.K / sqrt(u)
	}
	lo, err = finiteValue(lo)
	if err != nil {
		return [2]T{}, err
	}
	hi, err = finiteValue(hi)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{lo, hi}, nil
}
