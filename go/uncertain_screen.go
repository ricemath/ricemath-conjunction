package conjunction

import "math"

// apsisSelect returns the gradient of the largest std_dev over the formula sides that are possible
// at the nominal point, with that std_dev, and whether the q and apo seams are near.
func apsisSelect(v, u []float64, lower [][]float64) (selected []float64, largest float64, nearQ, nearApo bool, err error) {
	a1, e1, a2, e2 := v[0], v[1], v[2], v[3]
	q1, q2 := a1*(1-e1), a2*(1-e2)
	apo1, apo2 := a1*(1+e1), a2*(1+e2)
	qGradients := [2][]float64{{1 - e1, -a1, 0, 0}, {0, 0, 1 - e2, -a2}}
	apoGradients := [2][]float64{{1 + e1, a1, 0, 0}, {0, 0, 1 + e2, a2}}
	uq, err := Deviation([]float64{1 - e1, -a1, -(1 - e2), a2}, u, lower)
	if err != nil {
		return nil, 0, false, false, err
	}
	ua, err := Deviation([]float64{1 + e1, a1, -(1 + e2), -a2}, u, lower)
	if err != nil {
		return nil, 0, false, false, err
	}
	nearQ = uq > 0 && math.Abs(q1-q2) <= 2*uq
	nearApo = ua > 0 && math.Abs(apo1-apo2) <= 2*ua
	selected, largest = make([]float64, 4), -1.0
	for i, q := range qGradients {
		for j, apo := range apoGradients {
			if (!nearQ && i != b2i(q2 > q1)) || (!nearApo && j != b2i(apo2 < apo1)) {
				continue
			}
			gradient := make([]float64, 4)
			for k := range gradient {
				gradient[k] = q[k] - apo[k]
			}
			sigma, err := Deviation(gradient, u, lower)
			if err != nil {
				return nil, 0, false, false, err
			}
			if sigma > largest {
				largest, selected = sigma, gradient
			}
		}
	}
	return selected, largest, nearQ, nearApo, nil
}

func apsisWarning(v, u []float64) *Warning {
	names := []string{"a1", "e1", "a2", "e2"}
	for i, x := range v {
		sigma := u[i]
		ecc := names[i][0] == 'e'
		if sigma > 0 && (x-2*sigma < 0 || (ecc && x+2*sigma >= 1) || (!ecc && x-2*sigma <= 0)) {
			return &Warning{Kind: NearLimit, Input: names[i]}
		}
	}
	return nil
}

// apsisStep is the numerical step between the two forms of one polynomial at a tie.
func apsisStep(v []float64, nearQ, nearApo bool) float64 {
	a1, e1, e2 := v[0], v[1], v[3]
	step := 0.0
	for _, t := range []struct {
		near bool
		tie  float64
	}{{nearQ, a1 * (1 - e1) / (1 - e2)}, {nearApo, a1 * (1 + e1) / (1 + e2)}} {
		if t.near {
			step = math.Max(step, math.Abs(-(t.tie*e2)*2-(t.tie*(1-e2)-t.tie*(1+e2))))
		}
	}
	return step
}

func apsisUncertain[V Float](values, devs []V, corr [][]V) (Uncertain[V], error) {
	u, lower, err := prepare(values, devs, corr, []string{"a1", "e1", "a2", "e2"})
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := ApsisGap(values[0], values[1], values[2], values[3])
	if err != nil {
		return Uncertain[V]{}, err
	}
	v := []float64{float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3])}
	selected, largest, nearQ, nearApo, err := apsisSelect(v, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	warning := apsisWarning(v, u)
	if nearQ || nearApo {
		warning = &Warning{Kind: NearLimit, Input: "a2"}
	}
	if step := apsisStep(v, nearQ, nearApo); step > 0 {
		if step > 0.01*largest {
			return Uncertain[V]{}, &UnavailableError{Reason: "apsis numerical jump at a2"}
		}
		for i := range selected {
			selected[i] *= 1 + step/largest
		}
	}
	return finish(nominal, selected, u, lower, warning)
}

func b2i(b bool) int {
	if b {
		return 1
	}
	return 0
}

func durationWarning(miss, speed, d float64, u []float64, near bool) *Warning {
	switch {
	case u[0] > 0 && miss < 2*u[0]:
		return &Warning{Kind: NearLimit, Input: "miss"}
	case u[1] > 0 && speed <= 2*u[1]:
		return &Warning{Kind: NearLimit, Input: "speed"}
	case u[2] > 0 && d <= 2*u[2]:
		return &Warning{Kind: NearLimit, Input: "d"}
	case near:
		return &Warning{Kind: NearLimit, Input: "miss"}
	}
	return nil
}

func durationUncertain[V Float](values, devs []V, corr [][]V, full bool) (Uncertain[V], error) {
	u, lower, err := prepare(values, devs, corr, []string{"miss", "speed", "d"})
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := EncounterDuration(values[0], values[1], values[2])
	if err != nil {
		return Uncertain[V]{}, err
	}
	miss, speed, d := float64(values[0]), float64(values[1]), float64(values[2])
	distanceU, err := Deviation([]float64{-1, 0, 1}, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	near := distanceU > 0 && math.Abs(d-miss) <= 2*distanceU
	if miss >= d && (near || (miss <= d && (full || u[0] > 0 || u[2] > 0))) {
		return Uncertain[V]{}, &UnavailableError{Reason: "miss or d has no finite derivative at the tangent"}
	}
	gradient := make([]float64, 3)
	if miss < d {
		root := math.Sqrt((d - miss) * (d + miss))
		gradient = []float64{-2 * (miss / root) / speed, -2 * (root / speed) / speed, 2 * (d / root) / speed}
	}
	for i, sigma := range u {
		if !full && sigma <= 0 {
			gradient[i] = 0
		}
	}
	return finish(nominal, gradient, u, lower, durationWarning(miss, speed, d, u, near))
}

// ApsisGapU returns ApsisGap with its first-order uncertainty for independent inputs.
func ApsisGapU[V Float](a1, e1, a2, e2 Measured[V]) (Uncertain[V], error) {
	return apsisUncertain([]V{a1.Value, e1.Value, a2.Value, e2.Value},
		[]V{a1.StdDev, e1.StdDev, a2.StdDev, e2.StdDev}, nil)
}

// ApsisGapPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func ApsisGapPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return apsisUncertain(values, stdDevs, corr)
}

// EncounterDurationU returns EncounterDuration with its first-order uncertainty for independent inputs.
func EncounterDurationU[V Float](miss, speed, d Measured[V]) (Uncertain[V], error) {
	return durationUncertain([]V{miss.Value, speed.Value, d.Value},
		[]V{miss.StdDev, speed.StdDev, d.StdDev}, nil, false)
}

// EncounterDurationPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func EncounterDurationPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return durationUncertain(values, stdDevs, corr, true)
}
