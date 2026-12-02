package conjunction

import "math"

func normalSeries[T Float](c, h T) T {
	previous, he := T(1), c
	f, sum := h*T(0.5), T(1)
	for n := 1; n < 60; n++ {
		next := T(c*he) - T(T(n)*previous)
		previous, he = he, next
		f = f * h / T(n+2)
		if n%2 == 1 {
			term := T(he * f)
			sum += term
			if abs(term) <= epsilon[T]()*abs(sum) {
				break
			}
		}
	}
	return h * T(1/math.Sqrt2) * T(2/math.SqrtPi) * exp(-T(c*c)*T(0.5)) * sum
}

func normalMass[T Float](lo, hi, c, h T) (T, error) {
	if isFinite(c) && isFinite(h) && h*T(8) <= 1 && abs(c)*h <= 1 {
		return finiteValue(normalSeries(c, h))
	}
	s := T(1 / math.Sqrt2)
	var p T
	switch {
	case lo >= 0:
		p = erfc(lo*s) - erfc(hi*s)
	case hi <= 0:
		p = erfc(-T(hi*s)) - erfc(-T(lo*s))
	default:
		p = erf(hi*s) - erf(lo*s)
	}
	return finiteValue(p * T(0.5))
}

// NormalInterval returns Phi(hi)-Phi(lo), the dimensionless standard normal
// interval mass. Infinite bounds are allowed. InvalidInputError names lo or hi
// for NaN, or hi when hi<lo; NoValueError reports a nonfinite result.
func NormalInterval[T Float](lo, hi T) (T, error) {
	if isNaN(lo) {
		return 0, &InvalidInputError{Name: "lo", Reason: "must not be NaN"}
	}
	if isNaN(hi) {
		return 0, &InvalidInputError{Name: "hi", Reason: "must not be NaN"}
	}
	if hi < lo {
		return 0, &InvalidInputError{Name: "hi", Reason: "must be at least lo"}
	}
	if hi == lo {
		return 0, nil
	}
	return normalMass(lo, hi, T(lo*T(0.5))+T(hi*T(0.5)), T(hi*T(0.5))-T(lo*T(0.5)))
}

// NormalCentred returns Phi(centre+half)-Phi(centre-half), a dimensionless
// standard normal mass that preserves short widths. InvalidInputError checks
// finite centre, then finite nonnegative half; NoValueError reports nonfinite output.
func NormalCentred[T Float](centre, half T) (T, error) {
	if err := checkFinite("centre", centre); err != nil {
		return 0, err
	}
	if err := checkNonNegative("half", half); err != nil {
		return 0, err
	}
	if half == 0 {
		return 0, nil
	}
	return normalMass(centre-half, centre+half, centre, half)
}

// NormalUpperTail returns Q(x)=erfc(x/sqrt(2))/2, a dimensionless standard
// normal tail, including infinite thresholds. InvalidInputError names x for NaN.
func NormalUpperTail[T Float](x T) (T, error) {
	if isNaN(x) {
		return 0, &InvalidInputError{Name: "x", Reason: "must not be NaN"}
	}
	return erfc(x*T(1/math.Sqrt2)) * T(0.5), nil
}

// NormalUpperQuantile solves Q(x)=q for a dimensionless standard normal
// threshold. InvalidInputError names q unless 0<q<1; NoValueError reports
// failure to converge in eight Halley steps or a nonfinite result.
func NormalUpperQuantile[T Float](q T) (T, error) {
	if isNaN(q) || q <= 0 || q >= 1 {
		return 0, &InvalidInputError{Name: "q", Reason: "must be strictly between 0 and 1"}
	}
	if q == T(0.5) {
		return 0, nil
	}
	tail := fmin(q, T(1)-q)
	var x T
	if tail <= T(0.25) {
		x = sqrt(-T(2) * ln(tail))
	}
	for range 8 {
		z := x * T(1/math.Sqrt2)
		residual := erfc(z) - T(T(2)*tail)
		if tail > T(0.25) {
			residual = T((T(0.5)-tail)*T(2)) - erf(z)
		}
		derivative := T(1/math.Sqrt2) * T(2/math.SqrtPi) * exp(-T(x*x)*T(0.5))
		ratio := residual / derivative
		step := ratio / (T(1) - T(T(x*ratio)*T(0.5)))
		x += step
		if abs(step) <= T(2)*epsilon[T]()*fmax(abs(x), T(1)) {
			if q > T(0.5) {
				x = -x
			}
			return finiteValue(x)
		}
	}
	return 0, &NoValueError{Reason: "normal upper quantile did not converge in eight steps"}
}

// NormalQuantile solves Phi(x)=p by upper-tail symmetry, in dimensionless
// standard normal coordinates. InvalidInputError names p unless 0<p<1;
// NoValueError reports a nonfinite result or failure of the eight-step iteration.
func NormalQuantile[T Float](p T) (T, error) {
	if isNaN(p) || p <= 0 || p >= 1 {
		return 0, &InvalidInputError{Name: "p", Reason: "must be strictly between 0 and 1"}
	}
	if p == T(0.5) {
		return 0, nil
	}
	x, err := NormalUpperQuantile(p)
	return -x, err
}
