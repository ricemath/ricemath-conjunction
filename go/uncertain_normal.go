package conjunction

import "math"

func density(x float64) float64 { return math.Exp(-0.5*x*x) / math.Sqrt(2*math.Pi) }

// prepare checks the counts, the standard deviations and the correlation matrix, in this order.
func prepare[V Float](values, devs []V, corr [][]V, names []string) (u []float64, lower [][]float64, err error) {
	if shapeErr := propagateShape(values, devs, len(names)); shapeErr != nil {
		return nil, nil, shapeErr
	}
	u, err = StdDevs(devs, names)
	if err != nil {
		return nil, nil, err
	}
	lower, err = Factor(corr, len(names))
	return u, lower, err
}

// propagateShape checks the number of values and deviations of a propagate form.
func propagateShape[V Float](values, devs []V, n int) error {
	if len(values) != n || len(devs) != n {
		return &InvalidInputError{Name: "values", Reason: "must have one entry per input"}
	}
	return nil
}

// normalGeometry returns the center c, the half width h, the gradient and the gradients of c and h.
func normalGeometry(a, b float64, centered bool) (c, h float64, gradient, cg, hg []float64) {
	if centered {
		lo, hi := a-b, a+b
		gc := -density(hi) * math.Expm1(2*a*b)
		if a >= 0 {
			gc = density(lo) * math.Expm1(-2*a*b)
		}
		return a, b, []float64{gc, density(lo) + density(hi)}, []float64{1, 0}, []float64{0, 1}
	}
	return a*0.5 + b*0.5, b*0.5 - a*0.5, []float64{-density(a), density(b)}, []float64{0.5, 0.5}, []float64{-0.5, 0.5}
}

// normalSeamStep returns the numerical step between the series and the erfc forms at a nearby seam,
// and whether a seam is near.
func normalSeamStep(c, h, uh float64, cg, hg, u []float64, lower [][]float64) (step float64, near bool, err error) {
	if math.IsInf(c, 0) || math.IsNaN(c) || math.IsInf(h, 0) || math.IsNaN(h) {
		return 0, false, nil
	}
	pg := []float64{cg[0]*h + hg[0]*c, cg[1]*h + hg[1]*c}
	pu, err := Deviation(pg, u, lower)
	if err != nil {
		return 0, false, err
	}
	nearWidth := uh > 0 && math.Abs(h-0.125) <= 2*uh
	nearProduct := pu > 0 && math.Abs(math.Abs(c)*h-1) <= 2*pu
	if !nearWidth && !nearProduct {
		return 0, false, nil
	}
	seam := 1 / math.Abs(c)
	if nearWidth {
		seam = 0.125
	}
	s := 1 / math.Sqrt2
	l, r := (c-seam)*s, (c+seam)*s
	var direct float64
	switch {
	case l >= 0:
		direct = (math.Erfc(l) - math.Erfc(r)) * 0.5
	case r <= 0:
		direct = (math.Erfc(-r) - math.Erfc(-l)) * 0.5
	default:
		direct = (math.Erf(r) - math.Erf(l)) * 0.5
	}
	return math.Abs(normalSeries(c, seam) - direct), true, nil
}

func normalPair[V Float](values, devs []V, corr [][]V, centered bool) (Uncertain[V], error) {
	names := []string{"lo", "hi"}
	if centered {
		names = []string{"centre", "half"}
	}
	u, lower, err := prepare(values, devs, corr, names)
	if err != nil {
		return Uncertain[V]{}, err
	}
	var nominal V
	if centered {
		nominal, err = NormalCentred(values[0], values[1])
	} else {
		nominal, err = NormalInterval(values[0], values[1])
	}
	if err != nil {
		return Uncertain[V]{}, err
	}
	c, h, gradient, cg, hg := normalGeometry(float64(values[0]), float64(values[1]), centered)
	uh, err := Deviation(hg, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	var warning *Warning
	if uh > 0 && h < 2*uh {
		warning = &Warning{Kind: NearLimit, Input: names[1]}
	}
	step, near, err := normalSeamStep(c, h, uh, cg, hg, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	if near {
		warning = &Warning{Kind: NearLimit, Input: names[1]}
	}
	if step > 0 {
		sigma, err := Deviation(gradient, u, lower)
		if err != nil {
			return Uncertain[V]{}, err
		}
		if step > 0.01*sigma {
			return Uncertain[V]{}, &UnavailableError{Reason: "normal interval numerical seam at half"}
		}
		for i := range gradient {
			gradient[i] *= 1 + step/sigma
		}
	}
	return finish(nominal, gradient, u, lower, warning)
}

// mode 0 is the upper tail, 1 the upper quantile and 2 the quantile.
func normalSingle[V Float](values, devs []V, corr [][]V, mode int, full bool) (Uncertain[V], error) {
	name := [3]string{"x", "q", "p"}[mode]
	if err := propagateShape(values, devs, 1); err != nil {
		return Uncertain[V]{}, err
	}
	us, err := StdDevs(devs, []string{name})
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 1)
	if err != nil {
		return Uncertain[V]{}, err
	}
	var nominal V
	switch mode {
	case 0:
		nominal, err = NormalUpperTail(values[0])
	case 1:
		nominal, err = NormalUpperQuantile(values[0])
	default:
		nominal, err = NormalQuantile(values[0])
	}
	if err != nil {
		return Uncertain[V]{}, err
	}
	x, u := float64(values[0]), us[0]
	derivative := 0.0
	switch {
	case !full && u == 0:
	case mode == 0:
		derivative = -density(x)
	default:
		quantile, err := NormalUpperQuantile(x)
		if err != nil {
			return Uncertain[V]{}, err
		}
		derivative = 1 / density(quantile)
		if mode == 1 {
			derivative = -derivative
		}
	}
	var warning *Warning
	if mode != 0 && u > 0 && (x-2*u <= 0 || x+2*u >= 1) {
		warning = &Warning{Kind: NearLimit, Input: name}
	}
	return finish(nominal, []float64{derivative}, us, lower, warning)
}

// NormalIntervalU returns NormalInterval with its first-order uncertainty for independent inputs.
func NormalIntervalU[V Float](lo, hi Measured[V]) (Uncertain[V], error) {
	return normalPair([]V{lo.Value, hi.Value}, []V{lo.StdDev, hi.StdDev}, nil, false)
}

// NormalIntervalPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func NormalIntervalPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return normalPair(values, stdDevs, corr, false)
}

// NormalCentredU returns NormalCentred with its first-order uncertainty for independent inputs.
func NormalCentredU[V Float](center, half Measured[V]) (Uncertain[V], error) {
	return normalPair([]V{center.Value, half.Value}, []V{center.StdDev, half.StdDev}, nil, true)
}

// NormalCentredPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func NormalCentredPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return normalPair(values, stdDevs, corr, true)
}

// NormalUpperTailU returns NormalUpperTail with its first-order uncertainty.
func NormalUpperTailU[V Float](x Measured[V]) (Uncertain[V], error) {
	return normalSingle([]V{x.Value}, []V{x.StdDev}, nil, 0, false)
}

// NormalUpperTailPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func NormalUpperTailPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return normalSingle(values, stdDevs, corr, 0, true)
}

// NormalUpperQuantileU returns NormalUpperQuantile with its first-order uncertainty.
func NormalUpperQuantileU[V Float](q Measured[V]) (Uncertain[V], error) {
	return normalSingle([]V{q.Value}, []V{q.StdDev}, nil, 1, false)
}

// NormalUpperQuantilePropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func NormalUpperQuantilePropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return normalSingle(values, stdDevs, corr, 1, true)
}

// NormalQuantileU returns NormalQuantile with its first-order uncertainty.
func NormalQuantileU[V Float](p Measured[V]) (Uncertain[V], error) {
	return normalSingle([]V{p.Value}, []V{p.StdDev}, nil, 2, false)
}

// NormalQuantilePropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func NormalQuantilePropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return normalSingle(values, stdDevs, corr, 2, true)
}
