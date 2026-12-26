package conjunction

import "fmt"

// BatchError reports the first slice of a batch call with a wrong length.
type BatchError struct {
	Argument         string
	Expected, Actual int
}

func (e *BatchError) Error() string {
	return fmt.Sprintf("batch argument %s has length %d, expected %d", e.Argument, e.Actual, e.Expected)
}

// Result3 holds the value or the error of one lane of a batch call.
type Result3[T Float] struct {
	Value T
	Err   error
}

func checkCovParts[T Float](name string, c Cov3[T]) error {
	for _, v := range [6]T{c.Xx, c.Xy, c.Xz, c.Yy, c.Yz, c.Zz} {
		if err := checkFinite(name, v); err != nil {
			return err
		}
	}
	return nil
}

// isPositive is false for NaN, which a comparison like x <= 0 would let pass.
func isPositive[T Float](x T) bool { return x > 0 }

func isFiniteNonNeg[T Float](x T) bool { return isFinite(x) && x >= 0 }

func distance3Core[T Float](r [3]T, c Cov3[T], name string) (T, error) {
	bad := &InvalidInputError{Name: name, Reason: "the covariance must be positive definite"}
	if !isPositive(c.Xx) {
		return 0, bad
	}
	l11 := sqrt(c.Xx)
	l21 := c.Xy / l11
	l31 := c.Xz / l11
	p2 := c.Yy - l21*l21
	if !isPositive(p2) {
		return 0, bad
	}
	l22 := sqrt(p2)
	l32 := (c.Yz - l31*l21) / l22
	p3 := c.Zz - l31*l31 - l32*l32
	if !isPositive(p3) {
		return 0, bad
	}
	l33 := sqrt(p3)
	y1 := r[0] / l11
	y2 := (r[1] - l21*y1) / l22
	y3 := (r[2] - l31*y1 - l32*y2) / l33
	d := sqrt(y1*y1 + y2*y2 + y3*y3)
	if !isFinite(d) {
		return 0, &NoValueError{Reason: "the distance is above the largest value of the type"}
	}
	return d, nil
}

// Mahalanobis3d returns the miss distance in standard deviations in three dimensions,
// sqrt(r^T C^-1 r) with r = r2 - r1 and C = c1 + c2, by a Cholesky factor (no inverse).
// Positions are in L, covariances in L^2, the result has no unit. InvalidInputError names
// r1, r2, c1 or c2 (in this order) for a part that is not finite, and c2 when c1 + c2 is
// not positive definite; NoValueError means the result is above the largest value.
func Mahalanobis3d[T Float](r1, r2 [3]T, c1, c2 Cov3[T]) (T, error) {
	for _, v := range r1 {
		if err := checkFinite("r1", v); err != nil {
			return 0, err
		}
	}
	for _, v := range r2 {
		if err := checkFinite("r2", v); err != nil {
			return 0, err
		}
	}
	if err := checkCovParts("c1", c1); err != nil {
		return 0, err
	}
	if err := checkCovParts("c2", c2); err != nil {
		return 0, err
	}
	c := Cov3[T]{c1.Xx + c2.Xx, c1.Xy + c2.Xy, c1.Xz + c2.Xz, c1.Yy + c2.Yy, c1.Yz + c2.Yz, c1.Zz + c2.Zz}
	return distance3Core([3]T{r2[0] - r1[0], r2[1] - r1[1], r2[2] - r1[2]}, c, "c2")
}

// Mahalanobis3dCombined returns sqrt(r^T C^-1 r) for one relative position r (L) and one
// combined covariance c (L^2). InvalidInputError names r or c; c is also named when it is
// not positive definite; NoValueError means the result is above the largest value.
func Mahalanobis3dCombined[T Float](r [3]T, c Cov3[T]) (T, error) {
	for _, v := range r {
		if err := checkFinite("r", v); err != nil {
			return 0, err
		}
	}
	if err := checkCovParts("c", c); err != nil {
		return 0, err
	}
	return distance3Core(r, c, "c")
}

// Mahalanobis3dBatch computes Mahalanobis3d for each lane and writes one Result3 per lane
// to out. All slices must have the length of r1; the first slice with another length gives
// a BatchError and nothing is written.
func Mahalanobis3dBatch[T Float](r1, r2 [][3]T, c1, c2 []Cov3[T], out []Result3[T]) error {
	n := len(r1)
	for _, a := range [4]struct {
		name string
		n    int
	}{{"r2", len(r2)}, {"c1", len(c1)}, {"c2", len(c2)}, {"out", len(out)}} {
		if a.n != n {
			return &BatchError{Argument: a.name, Expected: n, Actual: a.n}
		}
	}
	for i := range r1 {
		v, err := Mahalanobis3d(r1[i], r2[i], c1[i], c2[i])
		out[i] = Result3[T]{v, err}
	}
	return nil
}

// Mahalanobis3dTail returns erfc(d/sqrt 2) + sqrt(2/pi) d exp(-d^2/2), the chance that a
// three-dimensional normal error is at least d standard deviations long. It is not a
// collision probability; use PcFoster for that. InvalidInputError names d when d is not
// finite or is below 0.
func Mahalanobis3dTail[T Float](d T) (T, error) {
	if !isFiniteNonNeg(d) {
		return 0, &InvalidInputError{Name: "d", Reason: "must be finite and at least 0"}
	}
	const sqrt2OverPi = 0.7978845608028654
	p := erfc(d*0.7071067811865476) + T(sqrt2OverPi)*d*exp(-(d*d)*0.5)
	return fmin(p, 1), nil
}
