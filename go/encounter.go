package conjunction

func checkCov[T Float](name string, c Cov3[T]) error {
	ok := isFinite(c.Xx) && c.Xx >= 0 && isFinite(c.Xy) && isFinite(c.Xz) &&
		isFinite(c.Yy) && c.Yy >= 0 && isFinite(c.Yz) && isFinite(c.Zz) && c.Zz >= 0 &&
		c.Xy*c.Xy <= c.Xx*c.Yy && c.Xz*c.Xz <= c.Xx*c.Zz && c.Yz*c.Yz <= c.Yy*c.Zz
	if !ok {
		return &InvalidInputError{Name: name, Reason: "not a positive semidefinite covariance"}
	}
	return nil
}

func covarianceForm[T Float](c Cov3[T], a, b [3]T) T {
	s := T(T(a[0]*c.Xx)*b[0]) + T(T(a[0]*c.Xy)*b[1])
	s += T(T(a[0]*c.Xz) * b[2])
	s += T(T(a[1]*c.Xy) * b[0])
	s += T(T(a[1]*c.Yy) * b[1])
	s += T(T(a[1]*c.Yz) * b[2])
	s += T(T(a[2]*c.Xz) * b[0])
	s += T(T(a[2]*c.Yz) * b[1])
	s += T(T(a[2]*c.Zz) * b[2])
	return s
}

// EncounterPlane returns xm=miss, zm=0 and x^T(C1+C2)x, x^T(C1+C2)z, z^T(C1+C2)z
// using EncounterFrame axes and separate nine-product forms for each covariance.
// States use L and L/t, covariance L^2; output mean uses L and covariance L^2.
// InvalidInputError checks s1, s2, c1, c2 in order, requiring finite covariance
// entries, nonnegative diagonals and 2x2 minors. NoValueError means zero relative
// velocity or a nonfinite result. Singular covariances are accepted.
func EncounterPlane[T Float](s1 State[T], s2 State[T], c1 Cov3[T], c2 Cov3[T]) (Encounter[T], error) {
	if err := checkState("s1", &s1); err != nil {
		return Encounter[T]{}, err
	}
	if err := checkState("s2", &s2); err != nil {
		return Encounter[T]{}, err
	}
	if err := checkCov("c1", c1); err != nil {
		return Encounter[T]{}, err
	}
	if err := checkCov("c2", c2); err != nil {
		return Encounter[T]{}, err
	}
	f, err := EncounterFrame(s1, s2)
	if err != nil {
		return Encounter[T]{}, err
	}
	a, err := ClosestApproach(s1, s2)
	if err != nil {
		return Encounter[T]{}, err
	}
	v := [5]T{a.Miss, 0, covarianceForm(c1, f.X, f.X) + covarianceForm(c2, f.X, f.X), covarianceForm(c1, f.X, f.Z) + covarianceForm(c2, f.X, f.Z), covarianceForm(c1, f.Z, f.Z) + covarianceForm(c2, f.Z, f.Z)}
	for _, x := range v {
		if _, err := finiteValue(x); err != nil {
			return Encounter[T]{}, err
		}
	}
	return Encounter[T]{v[0], v[1], v[2], v[3], v[4]}, nil
}
