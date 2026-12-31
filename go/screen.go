package conjunction

func checkEccentricity[T Float](name string, e T) error {
	if isFinite(e) && e >= 0 && e < 1 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite, at least 0 and less than 1"}
}

// ApsisGap returns max(q1,q2)-min(Q1,Q2) in L, with q=a*(1-e), Q=a*(1+e); containment uses -2*a*e.
// InvalidInputError checks a1>0, 0<=e1<1, a2>0, 0<=e2<1, all finite; NoValueError means a nonfinite result.
func ApsisGap[T Float](a1, e1, a2, e2 T) (T, error) {
	if err := checkPositive("a1", a1); err != nil {
		return 0, err
	}
	if err := checkEccentricity("e1", e1); err != nil {
		return 0, err
	}
	if err := checkPositive("a2", a2); err != nil {
		return 0, err
	}
	if err := checkEccentricity("e2", e2); err != nil {
		return 0, err
	}
	q1, apo1 := a1*(T(1)-e1), a1*(T(1)+e1)
	q2, apo2 := a2*(T(1)-e2), a2*(T(1)+e2)
	var gap T
	switch {
	case q1 >= q2 && apo1 <= apo2:
		gap = -T(a1*e1) * T(2)
	case q2 >= q1 && apo2 <= apo1:
		gap = -T(a2*e2) * T(2)
	default:
		gap = fmax(q1, q2) - fmin(apo1, apo2)
	}
	return finiteValue(gap)
}

// EncounterDuration returns 2*sqrt((d-miss)*(d+miss))/speed in t, or zero for miss>=d; lengths use L, speed L/t.
// InvalidInputError checks finite miss>=0, speed>0, then d>0; NoValueError means a nonfinite result.
func EncounterDuration[T Float](miss, speed, d T) (T, error) {
	if err := checkNonNegative("miss", miss); err != nil {
		return 0, err
	}
	if err := checkPositive("speed", speed); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if miss >= d {
		return finiteValue(T(0))
	}
	// Normalize the chord before taking roots; preserve d-miss at tangency.
	chord := fmin(T(sqrt((d-miss)/d)*sqrt(T(1)+miss/d)), T(1))
	ratio := d / speed
	if !isFinite(ratio) {
		return finiteValue(T(T(d*chord)/speed) * T(2))
	}
	minNormal := fromF64[T](0x1p-1022)
	if is32[T]() {
		minNormal = T(0x1p-126)
	}
	if ratio < minNormal {
		return finiteValue(T(d/(speed*T(0.5))) * chord)
	}
	return finiteValue(ratio * T(T(2)*chord))
}

type ellipsoidPath[T Float] struct {
	p, q        [3]T
	speed, root T
	intersects  bool
}

func checkEllipsoidInputs[T Float](dr, dv, axes [3]T) error {
	for _, v := range dr {
		if err := checkFinite("dr", v); err != nil {
			return err
		}
	}
	for _, v := range dv {
		if err := checkFinite("dv", v); err != nil {
			return err
		}
	}
	for _, v := range axes {
		if err := checkPositive("axes", v); err != nil {
			return err
		}
	}
	return nil
}

func makeEllipsoidPath[T Float](dr, dv, axes [3]T) (ellipsoidPath[T], error) {
	path := ellipsoidPath[T]{}
	if err := checkEllipsoidInputs(dr, dv, axes); err != nil {
		return path, err
	}
	for i := range dr {
		path.p[i] = dr[i] / axes[i]
		path.q[i] = dv[i] / axes[i]
	}
	speed, err := finiteValue(fmax(fmax(abs(path.q[0]), abs(path.q[1])), abs(path.q[2])))
	if err != nil {
		return path, err
	}
	if speed == 0 {
		return path, &NoValueError{Reason: "the relative velocity is zero"}
	}
	path.speed = speed
	path.q = div(path.q, speed)
	length, err := finiteValue(norm(cross(path.p, path.q)))
	if err != nil {
		return path, err
	}
	magnitude := sqrt(dot(path.q, path.q))
	if length > magnitude {
		return path, nil
	}
	path.intersects = true
	path.root, err = finiteValue(sqrt((magnitude - length) * (magnitude + length)))
	return path, err
}

// EllipsoidEntryExit returns ordered times (t) on dr+t*dv at an ellipsoid boundary, via rescaled stable roots C/A.
// Position and positive semi-axes use L, velocity L/t. InvalidInputError checks finite dr, dv, then positive finite axes.
// NoValueError means a miss, zero velocity, or nonfinite intermediate/result; negative times and tangency are valid.
func EllipsoidEntryExit[T Float](dr, dv, axes [3]T) ([2]T, error) {
	path, err := makeEllipsoidPath(dr, dv, axes)
	if err != nil {
		return [2]T{}, err
	}
	a := dot(path.q, path.q)
	b, err := finiteValue(dot(path.p, path.q))
	if err != nil {
		return [2]T{}, err
	}
	if !path.intersects {
		return [2]T{}, &NoValueError{Reason: "the path misses the ellipsoid"}
	}
	stable := -b - copysign(path.root, b)
	var r1, r2 T
	if stable != 0 {
		length := norm(path.p)
		c := (length - T(1)) * (length + T(1))
		r1, r2 = stable/a, c/stable
	}
	lo, err := finiteValue(fmin(r1, r2) / path.speed)
	if err != nil {
		return [2]T{}, err
	}
	hi, err := finiteValue(fmax(r1, r2) / path.speed)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{lo, hi}, nil
}

// EllipsoidDuration returns 2*sqrt(discriminant)/A divided by scaled speed, in t; misses and tangencies return zero.
// Position and semi-axes use L, velocity L/t. InvalidInputError checks finite dr, dv, then positive finite axes.
// NoValueError means zero velocity or a nonfinite intermediate/result.
func EllipsoidDuration[T Float](dr, dv, axes [3]T) (T, error) {
	path, err := makeEllipsoidPath(dr, dv, axes)
	if err != nil {
		return 0, err
	}
	a := dot(path.q, path.q)
	if !path.intersects {
		return 0, nil
	}
	return finiteValue((T(2) * path.root / a) / path.speed)
}
