package conjunction

import "math"

func smallRadiusUncertain[V Float](values, devs []V, corr [][]V) (Uncertain[V], error) {
	names := []string{"xm", "zm", "sxx", "sxz", "szz", "r"}
	if err := propagateShape(values, devs, 6); err != nil {
		return Uncertain[V]{}, err
	}
	u, err := StdDevs(devs, names)
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 6)
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := PcSmallRadius(Encounter[V]{Xm: values[0], Zm: values[1], Sxx: values[2], Sxz: values[3], Szz: values[4]}, values[5])
	if err != nil {
		return Uncertain[V]{}, err
	}
	v := make([]float64, 6)
	for i, x := range values {
		v[i] = float64(x)
	}
	xm, zm, sxx, sxz, szz, r := v[0], v[1], v[2], v[3], v[4], v[5]
	det := sxx*szz - sxz*sxz
	q := xm*xm*szz - 2*xm*zm*sxz + zm*zm*sxx
	x := 0.5 * q / det
	y := r * r / (2 * math.Sqrt(det))
	detSlope := []float64{0, 0, szz, -2 * sxz, sxx, 0}
	dq := []float64{2 * (xm*szz - zm*sxz), 2 * (zm*sxx - xm*sxz), zm * zm, -2 * xm * zm, xm * xm, 0}
	weight := math.Exp(-x)
	gradient := make([]float64, 6)
	for i := range gradient {
		gx := 0.5 * (dq[i] - q/det*detSlope[i]) / det
		gy := -y * detSlope[i] / (2 * det)
		if i == 5 {
			gy = r / math.Sqrt(det)
		}
		gradient[i] = weight * (gy - y*gx)
	}
	var warning *Warning
	if u[5] > 0 && v[5]-2*u[5] <= 0 {
		warning = &Warning{Kind: NearLimit, Input: names[5]}
	}
	return finish(nominal, gradient, u, lower, warning)
}

// PcSmallRadiusU returns PcSmallRadius with its first-order uncertainty for independent inputs.
func PcSmallRadiusU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (Uncertain[V], error) {
	return smallRadiusUncertain([]V{xm.Value, zm.Value, sxx.Value, sxz.Value, szz.Value, r.Value},
		[]V{xm.StdDev, zm.StdDev, sxx.StdDev, sxz.StdDev, szz.StdDev, r.StdDev}, nil)
}

// PcSmallRadiusPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcSmallRadiusPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return smallRadiusUncertain(values, stdDevs, corr)
}

// Principal2Uncertain holds one Uncertain per output of Principal2d. An output with no
// linear uncertainty has Err set and NaN Value and StdDev.
type Principal2Uncertain[V Float] struct{ VarMajor, VarMinor, Angle Uncertain[V] }

func principalUncertain[V Float](values, devs []V, corr [][]V, exactOK bool) (Principal2Uncertain[V], error) {
	if err := propagateShape(values, devs, 3); err != nil {
		return Principal2Uncertain[V]{}, err
	}
	u, err := StdDevs(devs, []string{"sxx", "sxy", "syy"})
	if err != nil {
		return Principal2Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 3)
	if err != nil {
		return Principal2Uncertain[V]{}, err
	}
	p, err := Principal2d(values[0], values[1], values[2])
	if err != nil {
		return Principal2Uncertain[V]{}, err
	}
	sxx, sxy, syy := float64(values[0]), float64(values[1]), float64(values[2])
	h := 0.5*sxx - 0.5*syy
	s := math.Hypot(h, sxy)
	uncertainInput := u[0] > 0 || u[1] > 0 || u[2] > 0
	uh := u[0]/2 + u[2]/2
	near := uncertainInput && s <= 2*math.Hypot(uh, u[1])
	var warning *Warning
	switch {
	case u[0] > 0 && sxx-2*u[0] <= 0:
		warning = &Warning{Kind: NearLimit, Input: "sxx"}
	case u[2] > 0 && syy-2*u[2] <= 0:
		warning = &Warning{Kind: NearLimit, Input: "syy"}
	case near:
		warning = &Warning{Kind: NearLimit, Input: "sxy"}
	}
	run := func(value V, g []float64) Uncertain[V] {
		out, err := finish(value, g, u, lower, warning)
		if err != nil {
			return Unusable[V]("an input has no finite derivative")
		}
		return out
	}
	if s == 0 && (uncertainInput || !exactOK) {
		reason := "no single slope where sxx = syy and sxy = 0"
		return Principal2Uncertain[V]{Unusable[V](reason), Unusable[V](reason), Unusable[V](reason)}, nil
	}
	ghh, gsy := 0.0, 0.0
	if s > 0 {
		ghh, gsy = h/s, sxy/s
	}
	major := []float64{0.5 + 0.5*ghh, gsy, 0.5 - 0.5*ghh}
	minor := []float64{0.5 - 0.5*ghh, -gsy, 0.5 + 0.5*ghh}
	angle := []float64{0, 0, 0}
	if s > 0 {
		s2 := s * s
		angle = []float64{-0.25 * sxy / s2, 0.5 * h / s2, 0.25 * sxy / s2}
	}
	out := Principal2Uncertain[V]{VarMajor: run(p.VarMajor, major), VarMinor: run(p.VarMinor, minor)}
	if near && uncertainInput {
		out.Angle = Unusable[V]("the angle jumps where sxx = syy and sxy = 0")
	} else {
		out.Angle = run(p.Angle, angle)
	}
	return out, nil
}

// Principal2dU returns Principal2d with the first-order uncertainty of each output.
func Principal2dU[V Float](sxx, sxy, syy Measured[V]) (Principal2Uncertain[V], error) {
	return principalUncertain([]V{sxx.Value, sxy.Value, syy.Value},
		[]V{sxx.StdDev, sxy.StdDev, syy.StdDev}, nil, true)
}

// Principal2dPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func Principal2dPropagate[V Float](values, stdDevs []V, corr [][]V) (Principal2Uncertain[V], error) {
	return principalUncertain(values, stdDevs, corr, false)
}
