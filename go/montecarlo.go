package conjunction

// MonteCarlo holds the counts and the dimensionless probability bounds of PcMonteCarlo.
// Hits is the number of strict collisions, Samples the number of six-value draws,
// Pc is Hits/Samples and Interval holds the lower and upper bound, both in [0,1].
// It stores results without checks or errors.
type MonteCarlo[T Float] struct {
	Hits, Samples int
	Pc            T
	Interval      [2]T
}

func factorCovariance[T Float](c *[6][6]T) ([6][6]T, error) {
	bad := &InvalidInputError{Name: "covariance", Reason: "must be finite, symmetric and positive semidefinite"}
	var lower [6][6]T
	for i := range c {
		for j := range c[i] {
			if !isFinite(c[i][j]) || c[j][i] != c[i][j] {
				return lower, bad
			}
		}
	}
	for i := range c {
		var current [6]T
		for j := 0; j <= i; j++ {
			previous := current
			if i != j {
				previous = lower[j]
			}
			residual := c[i][j]
			for k := 0; k < j; k++ {
				residual -= T(current[k] * previous[k])
			}
			residual, err := finiteValue(residual)
			if err != nil {
				return lower, err
			}
			var coefficient T
			switch {
			case i == j:
				if residual < 0 {
					return lower, bad
				}
				coefficient = sqrt(residual)
			case previous[j] == 0:
				if residual != 0 {
					return lower, bad
				}
			default:
				coefficient, err = finiteValue(residual / previous[j])
				if err != nil {
					return lower, err
				}
			}
			current[j] = coefficient
		}
		lower[i] = current
	}
	return lower, nil
}

func drawDistance[T Float](relative *State[T], factor *[6][6]T, draw []T) (T, error) {
	sample := [6]T{relative.R[0], relative.R[1], relative.R[2], relative.V[0], relative.V[1], relative.V[2]}
	var err error
	for i := range sample {
		for k := range draw {
			sample[i], err = finiteValue(sample[i] + T(factor[i][k]*draw[k]))
			if err != nil {
				return 0, err
			}
		}
	}
	position, velocity := [3]T{sample[0], sample[1], sample[2]}, [3]T{sample[3], sample[4], sample[5]}
	largest := fmax(fmax(abs(velocity[0]), abs(velocity[1])), abs(velocity[2]))
	if largest == 0 {
		return finiteValue(norm(position))
	}
	scaled := div(velocity, largest)
	return finiteValue(norm(cross(position, div(scaled, norm(scaled)))))
}

// PcMonteCarlo counts the hits among the draws that you supply and gives the fraction with a conservative binomial range. Relative holds the mean state at one epoch (L, L/t); covariance is the symmetric 6 by 6 matrix ordered rx ry rz vx vy vz (L^2, L^2/t, L^2/t^2); r is the positive combined radius in L; normals holds six independent standard normal values for each draw; alpha in (0,1) is the two-sided failure probability. A draw is a hit when the minimum distance on the straight relative path over all time is strictly less than r. There is no random generator. InvalidInputError names the first bad argument in call order (relative, covariance, r, normals, alpha); NoValueError reports a result that is not finite.
func PcMonteCarlo[T Float](relative State[T], covariance [6][6]T, r T, normals []T, alpha T) (MonteCarlo[T], error) {
	var none MonteCarlo[T]
	if err := checkState("relative", &relative); err != nil {
		return none, err
	}
	factor, err := factorCovariance(&covariance)
	if err != nil {
		return none, err
	}
	if err := checkPositive("r", r); err != nil {
		return none, err
	}
	samples := len(normals) / 6
	limit := 1 << 53
	if is32[T]() {
		limit = 1 << 24
	}
	finite := true
	for _, z := range normals {
		finite = finite && isFinite(z)
	}
	if samples == 0 || len(normals)%6 != 0 || !finite || samples > limit {
		return none, &InvalidInputError{Name: "normals", Reason: "finite six-component draws with an exactly representable nonzero count required"}
	}
	if !isFinite(alpha) || alpha <= 0 || alpha >= 1 {
		return none, &InvalidInputError{Name: "alpha", Reason: "must be finite and strictly between zero and one"}
	}
	hits := 0
	for d := 0; d < samples; d++ {
		distance, err := drawDistance(&relative, &factor, normals[6*d:6*d+6])
		if err != nil {
			return none, err
		}
		if distance < r {
			hits++
		}
	}
	count := T(samples)
	pc := T(hits) / count
	width := sqrt(T((ln(T(2))-ln(alpha))/count) * T(0.5))
	return MonteCarlo[T]{Hits: hits, Samples: samples, Pc: pc, Interval: [2]T{fmax(pc-width, 0), fmin(pc+width, 1)}}, nil
}
