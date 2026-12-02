package conjunction

import "math"

func sub[T Float](a, b [3]T) [3]T {
	return [3]T{a[0] - b[0], a[1] - b[1], a[2] - b[2]}
}

func scale[T Float](s T, a [3]T) [3]T {
	return [3]T{s * a[0], s * a[1], s * a[2]}
}

func div[T Float](a [3]T, s T) [3]T {
	return [3]T{a[0] / s, a[1] / s, a[2] / s}
}

func dot[T Float](a, b [3]T) T {
	return T(T(a[0]*b[0])+T(a[1]*b[1])) + T(a[2]*b[2])
}

func cross[T Float](a, b [3]T) [3]T {
	return [3]T{T(a[1]*b[2]) - T(a[2]*b[1]), T(a[2]*b[0]) - T(a[0]*b[2]), T(a[0]*b[1]) - T(a[1]*b[0])}
}

func norm[T Float](a [3]T) T {
	x, y, z := a[0], a[1], a[2]
	if isNaN(x) || isNaN(y) || isNaN(z) {
		return T(math.NaN())
	}
	m := fmax(fmax(abs(x), abs(y)), abs(z))
	if m == 0 || !isFinite(m) {
		return m
	}
	x, y, z = x/m, y/m, z/m
	return m * sqrt(T(T(x*x)+T(y*y))+T(z*z))
}
