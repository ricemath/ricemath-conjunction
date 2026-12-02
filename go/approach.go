package conjunction

func approachRelative[T Float](s1, s2 State[T]) ([3]T, [3]T, T, error) {
	if err := checkState("s1", &s1); err != nil {
		return [3]T{}, [3]T{}, 0, err
	}
	if err := checkState("s2", &s2); err != nil {
		return [3]T{}, [3]T{}, 0, err
	}
	dr, dv := sub(s2.R, s1.R), sub(s2.V, s1.V)
	speed, err := finiteValue(norm(dv))
	if err == nil && speed == 0 {
		err = &NoValueError{Reason: "the relative velocity is zero"}
	}
	return dr, dv, speed, err
}

func fallbackX[T Float](y [3]T) [3]T {
	e, yk, best := [3]T{1, 0, 0}, y[0], abs(y[0])
	if abs(y[1]) < best {
		e, yk, best = [3]T{0, 1, 0}, y[1], abs(y[1])
	}
	if abs(y[2]) < best {
		e, yk = [3]T{0, 0, 1}, y[2]
	}
	x := sub(e, scale(yk, y))
	return div(x, norm(x))
}

// ClosestApproach computes u=dv/|dv|, time=-dot(dr,u)/|dv| and miss=|dr cross u|.
// States use L and L/t; outputs use t, L and L/t. InvalidInputError checks s1 then s2;
// NoValueError means zero relative velocity or a nonfinite result.
func ClosestApproach[T Float](s1 State[T], s2 State[T]) (Approach[T], error) {
	dr, dv, speed, err := approachRelative(s1, s2)
	if err != nil {
		return Approach[T]{}, err
	}
	u := div(dv, speed)
	time, err := finiteValue(-dot(dr, u) / speed)
	if err != nil {
		return Approach[T]{}, err
	}
	miss, err := finiteValue(norm(cross(dr, u)))
	if err != nil {
		return Approach[T]{}, err
	}
	return Approach[T]{time, miss, speed}, nil
}

// EncounterFrame returns dimensionless axes y=dv/|dv|, z=unit(dr cross y), x=y cross z.
// States use L and L/t. At zero miss x projects the first least-aligned Cartesian axis.
// InvalidInputError checks s1 then s2; NoValueError means zero speed or nonfinite intermediates.
func EncounterFrame[T Float](s1 State[T], s2 State[T]) (Frame[T], error) {
	dr, dv, speed, err := approachRelative(s1, s2)
	if err != nil {
		return Frame[T]{}, err
	}
	y := div(dv, speed)
	n := cross(dr, y)
	nn := norm(n)
	if !isFinite(nn) {
		return Frame[T]{}, &NoValueError{Reason: "the cross product of the relative vectors is not finite"}
	}
	if nn == 0 {
		x := fallbackX(y)
		return Frame[T]{x, y, cross(x, y)}, nil
	}
	z := div(n, nn)
	return Frame[T]{cross(y, z), y, z}, nil
}

func unitScale[T Float](a [3]T) ([3]T, error) {
	m := fmax(fmax(abs(a[0]), abs(a[1])), abs(a[2]))
	if m == 0 {
		return [3]T{}, &NoValueError{Reason: "zero position or angular momentum"}
	}
	return div(a, m), nil
}

// RtnFrame returns dimensionless radial x=unit(r), normal z=unit(r cross v), y=z cross x.
// State position uses L and velocity L/t; scaling precedes the cross product.
// InvalidInputError names s for nonfinite inputs; NoValueError means zero position,
// zero angular momentum or nonfinite output.
func RtnFrame[T Float](s State[T]) (Frame[T], error) {
	if err := checkState("s", &s); err != nil {
		return Frame[T]{}, err
	}
	r, err := unitScale(s.R)
	if err != nil {
		return Frame[T]{}, err
	}
	v, err := unitScale(s.V)
	if err != nil {
		return Frame[T]{}, err
	}
	x := div(r, norm(r))
	n := cross(r, v)
	nn, err := finiteValue(norm(n))
	if err != nil {
		return Frame[T]{}, err
	}
	if nn == 0 {
		return Frame[T]{}, &NoValueError{Reason: "zero angular momentum"}
	}
	z := div(n, nn)
	y := cross(z, x)
	for _, a := range [3][3]T{x, y, z} {
		for _, v := range a {
			if _, err := finiteValue(v); err != nil {
				return Frame[T]{}, err
			}
		}
	}
	return Frame[T]{x, y, z}, nil
}

// CovRtnToInertial rotates covariance in L^2 by F^T C F using RtnFrame rows F.
// The state uses L and L/t. InvalidInputError checks s then c (finite entries,
// nonnegative diagonal); NoValueError means undefined RTN axes or nonfinite output.
func CovRtnToInertial[T Float](s State[T], c Cov3[T]) (Cov3[T], error) { return rotateRtn(s, c, true) }

// CovInertialToRtn rotates covariance in L^2 by F C F^T using RtnFrame rows F.
// The state uses L and L/t. InvalidInputError checks s then c (finite entries,
// nonnegative diagonal); NoValueError means undefined RTN axes or nonfinite output.
func CovInertialToRtn[T Float](s State[T], c Cov3[T]) (Cov3[T], error) { return rotateRtn(s, c, false) }

func rotateRtn[T Float](s State[T], c Cov3[T], transpose bool) (Cov3[T], error) {
	if err := checkState("s", &s); err != nil {
		return Cov3[T]{}, err
	}
	for _, v := range [6]T{c.Xx, c.Xy, c.Xz, c.Yy, c.Yz, c.Zz} {
		if !isFinite(v) {
			return Cov3[T]{}, &InvalidInputError{Name: "c", Reason: "finite entries and nonnegative variances required"}
		}
	}
	if c.Xx < 0 || c.Yy < 0 || c.Zz < 0 {
		return Cov3[T]{}, &InvalidInputError{Name: "c", Reason: "finite entries and nonnegative variances required"}
	}
	f, err := RtnFrame(s)
	if err != nil {
		return Cov3[T]{}, err
	}
	x, y, z := f.X, f.Y, f.Z
	if transpose {
		x, y, z = [3]T{x[0], y[0], z[0]}, [3]T{x[1], y[1], z[1]}, [3]T{x[2], y[2], z[2]}
	}
	product := func(a, b [3]T) T {
		return dot([3]T{T(T(c.Xx*a[0])+T(c.Xy*a[1])) + T(c.Xz*a[2]), T(T(c.Xy*a[0])+T(c.Yy*a[1])) + T(c.Yz*a[2]), T(T(c.Xz*a[0])+T(c.Yz*a[1])) + T(c.Zz*a[2])}, b)
	}
	return checkedCov([6]T{product(x, x), product(x, y), product(x, z), product(y, y), product(y, z), product(z, z)})
}

func checkedCov[T Float](a [6]T) (Cov3[T], error) {
	for _, v := range a {
		if _, err := finiteValue(v); err != nil {
			return Cov3[T]{}, err
		}
	}
	return Cov3[T]{a[0], a[1], a[2], a[3], a[4], a[5]}, nil
}

// EncounterPlaneRtn rotates each object's RTN covariance into inertial axes and
// applies EncounterPlane. States use L and L/t, covariances L^2; output uses L and L^2.
// InvalidInputError checks s1 then s2 and passes through c, c1 or c2 errors.
// NoValueError means undefined axes, equal velocities or nonfinite results.
func EncounterPlaneRtn[T Float](s1 State[T], s2 State[T], c1Rtn Cov3[T], c2Rtn Cov3[T]) (Encounter[T], error) {
	if err := checkState("s1", &s1); err != nil {
		return Encounter[T]{}, err
	}
	if err := checkState("s2", &s2); err != nil {
		return Encounter[T]{}, err
	}
	c1, err := CovRtnToInertial(s1, c1Rtn)
	if err != nil {
		return Encounter[T]{}, err
	}
	c2, err := CovRtnToInertial(s2, c2Rtn)
	if err != nil {
		return Encounter[T]{}, err
	}
	return EncounterPlane(s1, s2, c1, c2)
}

func relativeRtnFrame[T Float](s1, s2 State[T]) (Frame[T], error) {
	if err := checkState("s1", &s1); err != nil {
		return Frame[T]{}, err
	}
	if err := checkState("s2", &s2); err != nil {
		return Frame[T]{}, err
	}
	return RtnFrame(s1)
}

func projectRtn[T Float](f Frame[T], v [3]T) ([3]T, error) {
	var result [3]T
	for i, a := range [3][3]T{f.X, f.Y, f.Z} {
		r, err := finiteValue(dot(v, a))
		if err != nil {
			return [3]T{}, err
		}
		result[i] = r
	}
	return result, nil
}

// RelativeStateRtn projects dr=r2-r1 and dv=v2-v1 on object 1's epoch RTN axes.
// Position uses L and velocity L/t, with no rotating-frame correction.
// InvalidInputError checks s1 then s2; NoValueError means undefined axes or
// nonfinite output. Equal states are accepted.
func RelativeStateRtn[T Float](s1 State[T], s2 State[T]) (State[T], error) {
	f, err := relativeRtnFrame(s1, s2)
	if err != nil {
		return State[T]{}, err
	}
	r, err := projectRtn(f, sub(s2.R, s1.R))
	if err != nil {
		return State[T]{}, err
	}
	v, err := projectRtn(f, sub(s2.V, s1.V))
	if err != nil {
		return State[T]{}, err
	}
	return State[T]{r, v}, nil
}

// MissVectorRtn projects dr+t*dv at ClosestApproach time on object 1's epoch RTN axes.
// States use L and L/t; the result uses L. InvalidInputError checks s1 then s2;
// NoValueError means undefined axes, zero relative speed or nonfinite results.
func MissVectorRtn[T Float](s1 State[T], s2 State[T]) ([3]T, error) {
	f, err := relativeRtnFrame(s1, s2)
	if err != nil {
		return [3]T{}, err
	}
	a, err := ClosestApproach(s1, s2)
	if err != nil {
		return [3]T{}, err
	}
	r, v := sub(s2.R, s1.R), scale(a.T, sub(s2.V, s1.V))
	return projectRtn(f, [3]T{r[0] + v[0], r[1] + v[1], r[2] + v[2]})
}
