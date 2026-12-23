package conjunction

import "math"

func normalCDF(x float64) float64 { return math.Erfc(-x/math.Sqrt2) / 2 }

func sideSlope(p, s, a, dp, dlambda, da float64) float64 {
	ds := dlambda / (2 * s)
	upper := (a - p) / s
	lowerEdge := (-a - p) / s
	dUpper := (da-dp)/s - (a-p)*ds/(s*s)
	dLower := (-da-dp)/s - (-a-p)*ds/(s*s)
	return density(upper)*dUpper - density(lowerEdge)*dLower
}

func squareSlopes(v []float64) []float64 {
	xm, zm, sxx, sxz, szz, r := v[0], v[1], v[2], v[3], v[4], v[5]
	delta := math.Hypot(sxx-szz, 2*sxz)
	theta := 0.5 * math.Atan2(2*sxz, sxx-szz)
	c, s := math.Cos(theta), math.Sin(theta)
	mean := sxx/2 + szz/2
	lambda := [2]float64{mean + delta/2, mean - delta/2}
	p1, p2 := c*xm+s*zm, -s*xm+c*zm
	a := r * math.Sqrt(math.Pi) / 2
	sd1, sd2 := math.Sqrt(math.Max(lambda[0], 0)), math.Sqrt(math.Max(lambda[1], 0))
	mass := func(p, sd float64) float64 { return normalCDF((a-p)/sd) - normalCDF((-a-p)/sd) }
	m1, m2 := mass(p1, sd1), mass(p2, sd2)
	// Per input: (dp1, dp2, dlambda1, dlambda2, da). Covariance entries: q = v2' dS v1.
	cov := func(q, dl1, dl2 float64) [5]float64 { return [5]float64{q / delta * p2, -q / delta * p1, dl1, dl2, 0} }
	daR := math.Sqrt(math.Pi) / 2
	inputs := [6][5]float64{
		{c, -s, 0, 0, 0},
		{s, c, 0, 0, 0},
		cov(-c*s, c*c, s*s),
		cov(c*c-s*s, 2*c*s, -2*c*s),
		cov(c*s, s*s, c*c),
		{0, 0, 0, 0, daR},
	}
	out := make([]float64, 6)
	for i, in := range inputs {
		d1 := sideSlope(p1, sd1, a, in[0], in[2], in[4])
		d2 := sideSlope(p2, sd2, a, in[1], in[3], in[4])
		out[i] = m2*d1 + m1*d2
	}
	return out
}

func squareUncertain[V Float](values, devs []V, corr [][]V, full bool) (Uncertain[V], error) {
	if err := propagateShape(values, devs, 6); err != nil {
		return Uncertain[V]{}, err
	}
	u, err := StdDevs(devs, []string{"xm", "zm", "sxx", "sxz", "szz", "r"})
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 6)
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := PcEqualAreaSquare(Encounter[V]{Xm: values[0], Zm: values[1], Sxx: values[2], Sxz: values[3], Szz: values[4]}, values[5])
	if err != nil {
		return Uncertain[V]{}, err
	}
	v := make([]float64, 6)
	for i, x := range values {
		v[i] = float64(x)
	}
	covSd := u[2] + u[4] + 2*u[3]
	delta := math.Hypot(v[2]-v[4], 2*v[3])
	if (full || covSd > 0) && delta <= 2*covSd {
		return Uncertain[V]{}, &UnavailableError{Reason: "the principal axes are equal within 2 standard deviations, so the slope depends on the direction"}
	}
	gradient := squareSlopes(v)
	if !full {
		for i, sigma := range u {
			if sigma <= 0 {
				gradient[i] = 0
			}
		}
	}
	var warning *Warning
	for _, c := range []struct {
		sd, val float64
		name    string
	}{{u[5], v[5], "r"}, {u[2], v[2], "sxx"}, {u[4], v[4], "szz"}} {
		if c.sd > 0 && c.val-2*c.sd <= 0 {
			warning = &Warning{Kind: NearLimit, Input: c.name}
			break
		}
	}
	return finish(nominal, gradient, u, lower, warning)
}

// PcEqualAreaSquareU returns PcEqualAreaSquare with its first-order uncertainty for independent inputs.
func PcEqualAreaSquareU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (Uncertain[V], error) {
	return squareUncertain([]V{xm.Value, zm.Value, sxx.Value, sxz.Value, szz.Value, r.Value},
		[]V{xm.StdDev, zm.StdDev, sxx.StdDev, sxz.StdDev, szz.StdDev, r.StdDev}, nil, false)
}

// PcEqualAreaSquarePropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcEqualAreaSquarePropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return squareUncertain(values, stdDevs, corr, true)
}
