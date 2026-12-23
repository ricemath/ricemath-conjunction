package conjunction

import "math"

func besselWeight(x, y float64, k int) (float64, bool) {
	lead := 0.0
	if k != 0 {
		lead = math.Log(y)
	}
	if x == 0 {
		return math.Exp(-y + lead), true
	}
	logXY := math.Log(x * y)
	logTerm := -x - y + lead
	sum, m := 0.0, 0.0
	for range 1_048_576 {
		term := math.Exp(logTerm)
		sum += term
		if m*m > x*y && term <= 0x1p-52*sum*0.25 {
			return sum, true
		}
		logTerm += logXY - math.Log(m+1) - math.Log(m+1+float64(k))
		m++
	}
	return 0, false
}

func chanUncertain[V Float](values, devs []V, corr [][]V) (Uncertain[V], error) {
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
	nominal, err := PcChan(Encounter[V]{Xm: values[0], Zm: values[1], Sxx: values[2], Sxz: values[3], Szz: values[4]}, values[5])
	if err != nil {
		return Uncertain[V]{}, err
	}
	xm, zm, sxx, sxz, szz, r := float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3]), float64(values[4]), float64(values[5])
	det := sxx*szz - sxz*sxz
	q := xm*xm*szz - 2*xm*zm*sxz + zm*zm*sxx
	x := 0.5 * q / det
	y := r * r / (2 * math.Sqrt(det))
	detSlope := []float64{0, 0, szz, -2 * sxz, sxx, 0}
	dq := []float64{2 * (xm*szz - zm*sxz), 2 * (zm*sxx - xm*sxz), zm * zm, -2 * xm * zm, xm * xm, 0}
	gx, gy := make([]float64, 6), make([]float64, 6)
	for i := range gx {
		gx[i] = 0.5 * (dq[i] - q/det*detSlope[i]) / det
		gy[i] = -y * detSlope[i] / (2 * det)
	}
	gy[5] = r / math.Sqrt(det)
	fy, okY := besselWeight(x, y, 0)
	fx, okX := besselWeight(x, y, 1)
	if !okY || !okX {
		return Uncertain[V]{}, &UnavailableError{Reason: "the Chan derivative series did not converge"}
	}
	gradient := make([]float64, 6)
	for i := range gradient {
		gradient[i] = fy*gy[i] - fx*gx[i]
	}
	var warning *Warning
	if missU := math.Hypot(u[0], u[1]); missU > 0 && math.Hypot(xm, zm) <= 2*missU {
		warning = &Warning{Kind: NearLimit, Input: "xm"}
	}
	return finish(nominal, gradient, u, lower, warning)
}

// PcChanU returns PcChan with its first-order uncertainty for independent inputs.
func PcChanU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (Uncertain[V], error) {
	return chanUncertain([]V{xm.Value, zm.Value, sxx.Value, sxz.Value, szz.Value, r.Value},
		[]V{xm.StdDev, zm.StdDev, sxx.StdDev, sxz.StdDev, szz.StdDev, r.StdDev}, nil)
}

// PcChanPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcChanPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return chanUncertain(values, stdDevs, corr)
}
