package conjunction

import "math"

func apsisUncertain[V Float](values, devs []V, corr [][]V) (Uncertain[V], error) {
	names := []string{"a1", "e1", "a2", "e2"}
	if err := propagateShape(values, devs, 4); err != nil {
		return Uncertain[V]{}, err
	}
	u, err := StdDevs(devs, names)
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 4)
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := ApsisGap(values[0], values[1], values[2], values[3])
	if err != nil {
		return Uncertain[V]{}, err
	}
	a1, e1, a2, e2 := float64(values[0]), float64(values[1]), float64(values[2]), float64(values[3])
	q1, q2 := a1*(1-e1), a2*(1-e2)
	apo1, apo2 := a1*(1+e1), a2*(1+e2)
	qGradients := [2][]float64{{1 - e1, -a1, 0, 0}, {0, 0, 1 - e2, -a2}}
	apoGradients := [2][]float64{{1 + e1, a1, 0, 0}, {0, 0, 1 + e2, a2}}
	uq, err := Deviation([]float64{1 - e1, -a1, -(1 - e2), a2}, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	ua, err := Deviation([]float64{1 + e1, a1, -(1 + e2), -a2}, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	nearQ := uq > 0 && math.Abs(q1-q2) <= 2*uq
	nearApo := ua > 0 && math.Abs(apo1-apo2) <= 2*ua
	selected := make([]float64, 4)
	largest := -1.0
	for i, q := range qGradients {
		if !nearQ && i != b2i(q2 > q1) {
			continue
		}
		for j, apo := range apoGradients {
			if !nearApo && j != b2i(apo2 < apo1) {
				continue
			}
			gradient := make([]float64, 4)
			for k := range gradient {
				gradient[k] = q[k] - apo[k]
			}
			sigma, err := Deviation(gradient, u, lower)
			if err != nil {
				return Uncertain[V]{}, err
			}
			if sigma > largest {
				largest, selected = sigma, gradient
			}
		}
	}
	var warning *Warning
	for i, x := range []float64{a1, e1, a2, e2} {
		sigma := u[i]
		ecc := names[i][0] == 'e'
		if sigma > 0 && (x-2*sigma < 0 || (ecc && x+2*sigma >= 1) || (!ecc && x-2*sigma <= 0)) {
			warning = &Warning{Kind: NearLimit, Input: names[i]}
			break
		}
	}
	if nearQ || nearApo {
		warning = &Warning{Kind: NearLimit, Input: "a2"}
	}
	step := 0.0
	for _, t := range []struct {
		near bool
		tie  float64
	}{{nearQ, q1 / (1 - e2)}, {nearApo, apo1 / (1 + e2)}} {
		if t.near {
			step = math.Max(step, math.Abs(-(t.tie*e2)*2-(t.tie*(1-e2)-t.tie*(1+e2))))
		}
	}
	if step > 0 {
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

func durationUncertain[V Float](values, devs []V, corr [][]V, full bool) (Uncertain[V], error) {
	if err := propagateShape(values, devs, 3); err != nil {
		return Uncertain[V]{}, err
	}
	u, err := StdDevs(devs, []string{"miss", "speed", "d"})
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 3)
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := EncounterDuration(values[0], values[1], values[2])
	if err != nil {
		return Uncertain[V]{}, err
	}
	miss, speed, d := float64(values[0]), float64(values[1]), float64(values[2])
	um, uv, ud := u[0], u[1], u[2]
	distanceU, err := Deviation([]float64{-1, 0, 1}, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	near := distanceU > 0 && math.Abs(d-miss) <= 2*distanceU
	if miss >= d && (near || (miss <= d && (full || um > 0 || ud > 0))) {
		return Uncertain[V]{}, &UnavailableError{Reason: "miss or d has no finite derivative at the tangent"}
	}
	gradient := make([]float64, 3)
	if miss < d {
		root := math.Sqrt((d - miss) * (d + miss))
		gradient = []float64{-2 * (miss / root) / speed, -2 * (root / speed) / speed, 2 * (d / root) / speed}
	}
	if !full {
		for i, sigma := range u {
			if sigma <= 0 {
				gradient[i] = 0
			}
		}
	}
	var warning *Warning
	switch {
	case um > 0 && miss < 2*um:
		warning = &Warning{Kind: NearLimit, Input: "miss"}
	case uv > 0 && speed <= 2*uv:
		warning = &Warning{Kind: NearLimit, Input: "speed"}
	case ud > 0 && d <= 2*ud:
		warning = &Warning{Kind: NearLimit, Input: "d"}
	case near:
		warning = &Warning{Kind: NearLimit, Input: "miss"}
	}
	return finish(nominal, gradient, u, lower, warning)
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
