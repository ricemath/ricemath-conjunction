package conjunction

import (
	"math"
	"slices"
)

func fosterLegendre[T Float](x T) (T, T) {
	previous, current := T(1), x
	for n := 1; n < 20; n++ {
		next := (T(T(T(2*n+1)*x)*current) - T(T(n)*previous)) / T(n+1)
		previous, current = current, next
	}
	derivative := T(20) * (T(x*current) - previous) / (T(x*x) - T(1))
	return current, derivative
}

func fosterQuadrature[T Float]() ([10][2]T, error) {
	var rule [10][2]T
	for i := range rule {
		x := cos(T(math.Pi) * (T(i+1) - T(0.5)*T(0.5)) / (T(20) + T(0.5)))
		converged := false
		for range 100 {
			polynomial, derivative := fosterLegendre(x)
			step := polynomial / derivative
			x -= step
			if abs(step) <= T(2)*epsilon[T]() {
				converged = true
				break
			}
		}
		if !converged {
			return rule, &NoConvergenceError{Reason: "Legendre node iteration"}
		}
		_, derivative := fosterLegendre(x)
		rule[i] = [2]T{x, T(2) / ((T(1) - T(x*x)) * derivative * derivative)}
	}
	return rule, nil
}

type fosterDisk[T Float] struct{ radius, xp, zp, s1, s2, centre T }

func (d fosterDisk[T]) integrand(t T) (T, error) {
	h := d.radius * cos(t)
	delta := (T(d.radius*sin(t)) - d.xp) / d.s1
	chord, err := NormalCentred(d.centre, h/d.s2)
	if err != nil {
		return 0, err
	}
	density := exp(-T(delta*delta)*T(0.5)) * T(1/math.Sqrt2) * T(2/math.SqrtPi) * T(0.5)
	return finiteValue((h / d.s1) * density * chord)
}

func (d fosterDisk[T]) breakPoints() [40]T {
	halfPi := T(math.Pi) * T(0.5)
	var points [40]T
	for i := range points {
		points[i] = halfPi
	}
	points[0] = -halfPi
	slot := 1
	for _, j := range [...]int{-8, -4, -2, -1, 0, 1, 2, 4, 8} {
		offset := T(j)
		x := (d.xp + T(offset*d.s1)) / d.radius
		if x > -1 && x < 1 {
			points[slot] = asin(x)
			slot++
		}
		z := (abs(d.zp) + T(offset*d.s2)) / d.radius
		if z > 0 && z < 1 {
			angle := acos(z)
			points[slot], points[slot+1] = -angle, angle
			slot += 2
		}
	}
	slices.Sort(points[:])
	return points
}

func (d fosterDisk[T]) composite(a, b T, panels int, rule [10][2]T) (T, error) {
	width := (b - a) / T(panels)
	half := width * T(0.5)
	var sum T
	for panel := 0; panel < panels; panel++ {
		midpoint := a + T((T(panel)+T(0.5))*width)
		for _, pair := range rule {
			offset := T(half * pair[0])
			left, err := d.integrand(midpoint - offset)
			if err != nil {
				return 0, err
			}
			right, err := d.integrand(midpoint + offset)
			if err != nil {
				return 0, err
			}
			sum += T(pair[1] * T(left+right))
		}
	}
	return finiteValue(half * sum)
}

func (d fosterDisk[T]) piece(a, b T, rule [10][2]T) (T, error) {
	previous, err := d.composite(a, b, 1, rule)
	if err != nil {
		return 0, err
	}
	for level := 1; level <= 10; level++ {
		next, err := d.composite(a, b, 1<<level, rule)
		if err != nil {
			return 0, err
		}
		if abs(next-previous) <= sqrt(epsilon[T]())*next {
			return next, nil
		}
		previous = next
	}
	return 0, &NoConvergenceError{Reason: "Foster composite quadrature"}
}

// PcFoster integrates the encounter Gaussian over x^2+z^2<=r^2 using
// principal axes and normal chord masses. Miss and r use L, covariance L^2,
// probability is dimensionless. InvalidInputError checks encounter fields then
// positive finite r; NoValueError reports nonfinite arithmetic or zero minor
// deviation; NoConvergenceError reports failed node or quadrature iteration.
func PcFoster[T Float](e Encounter[T], r T) (T, error) {
	if err := checkEncounter(&e); err != nil {
		return 0, err
	}
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	p, err := Principal2d(e.Sxx, e.Sxz, e.Szz)
	if err != nil {
		return 0, err
	}
	s1, s2 := sqrt(p.VarMajor), sqrt(p.VarMinor)
	if s2 == 0 {
		return 0, &NoValueError{Reason: "the minor standard deviation is zero"}
	}
	c, s := cos(p.Angle), sin(p.Angle)
	xp, err := finiteValue(T(e.Xm*c) + T(e.Zm*s))
	if err != nil {
		return 0, err
	}
	zp, err := finiteValue(T(-e.Xm*s) + T(e.Zm*c))
	if err != nil {
		return 0, err
	}
	centre, err := finiteValue(-zp / s2)
	if err != nil {
		return 0, err
	}
	disk := fosterDisk[T]{r, xp, zp, s1, s2, centre}
	rule, err := fosterQuadrature[T]()
	if err != nil {
		return 0, err
	}
	points := disk.breakPoints()
	var probability T
	for i := 1; i < len(points); i++ {
		a, b := points[i-1], points[i]
		if a < b {
			piece, err := disk.piece(a, b, rule)
			if err != nil {
				return 0, err
			}
			probability += piece
		}
	}
	return finiteValue(fmin(probability, T(1)))
}
