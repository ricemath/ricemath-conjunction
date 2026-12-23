package conjunction

import "math"

func fosterGradient(v []float64) ([]float64, bool) {
	xm, zm, sxx, sxz, szz, r := v[0], v[1], v[2], v[3], v[4], v[5]
	det := sxx*szz - sxz*sxz
	halfTrace := sxx/2 + szz/2
	major := halfTrace + math.Sqrt(halfTrace*halfTrace-det)
	minor := det / major
	norm := 1 / (2 * math.Pi * math.Sqrt(det))
	rule := func(n int) []float64 {
		sum := make([]float64, 6)
		for k := 0; k < n; k++ {
			angle := 2 * math.Pi * float64(k) / float64(n)
			c, s := math.Cos(angle), math.Sin(angle)
			dx, dz := r*c-xm, r*s-zm
			q := (dx*dx*szz - 2*dx*dz*sxz + dz*dz*sxx) / det
			p := norm * math.Exp(-0.5*q)
			ax := (szz*dx - sxz*dz) / det
			az := (sxx*dz - sxz*dx) / det
			terms := [6]float64{-p * c, -p * s, -0.5 * p * ax * c, -p * az * c, -0.5 * p * az * s, p}
			for i, t := range terms {
				sum[i] += t
			}
		}
		h := 2 * math.Pi / float64(n)
		// every boundary integral has the arc element r dtheta
		for i := range sum {
			sum[i] *= h * r
		}
		return sum
	}
	n := 64
	wanted := 16 * r / math.Sqrt(minor)
	for float64(n) < wanted && n < 1<<18 {
		n *= 2
	}
	previous := rule(n)
	for n < 1<<21 {
		n *= 2
		current := rule(n)
		scale, diff := 0.0, 0.0
		for i := range current {
			scale = math.Max(scale, math.Abs(current[i]))
			diff = math.Max(diff, math.Abs(current[i]-previous[i]))
		}
		if diff <= 1e-13*scale {
			for _, x := range current {
				if math.IsNaN(x) || math.IsInf(x, 0) {
					return nil, false
				}
			}
			return current, true
		}
		previous = current
	}
	return nil, false
}

func fosterUncertain[V Float](values, devs []V, corr [][]V) (Uncertain[V], error) {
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
	nominal, err := PcFoster(Encounter[V]{Xm: values[0], Zm: values[1], Sxx: values[2], Sxz: values[3], Szz: values[4]}, values[5])
	if err != nil {
		return Uncertain[V]{}, err
	}
	wide := make([]float64, 6)
	for i, x := range values {
		wide[i] = float64(x)
	}
	gradient, ok := fosterGradient(wide)
	if !ok {
		return Uncertain[V]{}, &UnavailableError{Reason: "the Foster boundary integral did not converge"}
	}
	var warning *Warning
	if u[5] > 0 && wide[5] <= 2*u[5] {
		warning = &Warning{Kind: NearLimit, Input: "r"}
	}
	return finish(nominal, gradient, u, lower, warning)
}

// PcFosterU returns PcFoster with its first-order uncertainty for independent inputs.
func PcFosterU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (Uncertain[V], error) {
	return fosterUncertain([]V{xm.Value, zm.Value, sxx.Value, sxz.Value, szz.Value, r.Value},
		[]V{xm.StdDev, zm.StdDev, sxx.StdDev, sxz.StdDev, szz.StdDev, r.StdDev}, nil)
}

// PcFosterPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcFosterPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return fosterUncertain(values, stdDevs, corr)
}
