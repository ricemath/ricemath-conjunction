package conjunction

import "math"

// Principal2d returns eigenvalues (L^2) and major-axis angle (radians) of
// [[sxx,sxy],[sxy,syy]]: h=(sxx-syy)/2, major=(sxx+syy)/2+hypot(h,sxy),
// minor=det/major (zero for a zero matrix), angle=atan2(sxy,h)/2. At sxy=0,
// angle is zero if sxx>=syy, else pi/2. InvalidInputError checks sxx,sxy,syy
// in order, then positive semidefiniteness (sxy). NoValueError means overflow.
func Principal2d[T Float](sxx, sxy, syy T) (Principal2[T], error) {
	if err := checkNonNegative("sxx", sxx); err != nil {
		return Principal2[T]{}, err
	}
	if err := checkFinite("sxy", sxy); err != nil {
		return Principal2[T]{}, err
	}
	if err := checkNonNegative("syy", syy); err != nil {
		return Principal2[T]{}, err
	}
	if sxy*sxy > sxx*syy {
		return Principal2[T]{}, &InvalidInputError{Name: "sxy", Reason: "the matrix must be positive semidefinite"}
	}
	h := T(sxx*T(0.5)) - T(syy*T(0.5))
	major, err := finiteValue(T(sxx*T(0.5)) + T(syy*T(0.5)) + hypot(h, sxy))
	if err != nil {
		return Principal2[T]{}, err
	}
	var minor, angle T
	if major > 0 {
		minor = fmax((T(sxx*syy)-T(sxy*sxy))/major, T(0))
	}
	if sxy != 0 {
		angle = atan2(sxy, h) * T(0.5)
	} else if sxx < syy {
		angle = T(math.Pi) * T(0.5)
	}
	minor, err = finiteValue(minor)
	if err != nil {
		return Principal2[T]{}, err
	}
	return Principal2[T]{major, minor, angle}, nil
}

// Mahalanobis2d returns dimensionless sqrt(m^T C^-1 m) using Cholesky and hypot;
// mean uses L and covariance L^2. InvalidInputError checks finite xm,zm,sxx,sxz,szz
// in order, positive variances, then positive determinant (sxz on failure).
// NoValueError means a nonfinite result.
func Mahalanobis2d[T Float](e Encounter[T]) (T, error) {
	if err := checkEncounter(&e); err != nil {
		return 0, err
	}
	return finiteValue(mahalanobis(e))
}

func mahalanobis[T Float](e Encounter[T]) T {
	det := T(e.Sxx*e.Szz) - T(e.Sxz*e.Sxz)
	a := e.Xm / sqrt(e.Sxx)
	b := (e.Zm - T(e.Sxz*(e.Xm/e.Sxx))) / sqrt(det/e.Sxx)
	return hypot(a, b)
}

// PcSmallRadius returns dimensionless r^2/(2*sqrt(det(C)))*exp(-d^2/2), with
// d=Mahalanobis2d(e). Mean and radius use L, covariance L^2. It can exceed one.
// InvalidInputError follows Mahalanobis2d checks, then finite positive r ("r").
// NoValueError means a nonfinite result.
func PcSmallRadius[T Float](e Encounter[T], r T) (T, error) {
	if err := checkEncounter(&e); err != nil {
		return 0, err
	}
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	d := mahalanobis(e)
	det := T(e.Sxx*e.Szz) - T(e.Sxz*e.Sxz)
	return finiteValue(T(r*r) / (T(2) * sqrt(det)) * exp(-T(d*d)*T(0.5)))
}

func finiteValue[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
}
