package conjunction

import "math"

// abs, copysign and round are exact and match libm for both precisions.
// sqrt is correctly rounded; conversion back to float32 gives the float32 root.
// The other transcendental wrappers use Go math algorithms rather than Rust libm.
// Float32 inputs are evaluated in float64 and rounded back to T; agreement with
// Rust is within the fixture tolerances, not a promise of identical libm bits.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}

func fromF64[T Float](v float64) T { return T(v) }

func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func isNaN[T Float](x T) bool       { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool    { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T            { return T(math.Abs(float64(x))) }
func copysign[T Float](x, sign T) T { return T(math.Copysign(float64(x), float64(sign))) }
func round[T Float](x T) T          { return T(math.Round(float64(x))) }
func sqrt[T Float](x T) T           { return T(math.Sqrt(float64(x))) }
func cbrt[T Float](x T) T           { return T(math.Cbrt(float64(x))) }
func hypot[T Float](x, y T) T       { return T(math.Hypot(float64(x), float64(y))) }
func exp[T Float](x T) T            { return T(math.Exp(float64(x))) }

//nolint:revive // Keep the Rust Float method name required by the port contract.
func exp_m1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T     { return T(math.Log(float64(x))) }

//nolint:revive // Keep the Rust Float method name required by the port contract.
func ln_1p[T Float](x T) T    { return T(math.Log1p(float64(x))) }
func sin[T Float](x T) T      { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T      { return T(math.Cos(float64(x))) }
func tan[T Float](x T) T      { return T(math.Tan(float64(x))) }
func asin[T Float](x T) T     { return T(math.Asin(float64(x))) }
func acos[T Float](x T) T     { return T(math.Acos(float64(x))) }
func atan[T Float](x T) T     { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T { return T(math.Atan2(float64(x), float64(y))) }
func sinh[T Float](x T) T     { return T(math.Sinh(float64(x))) }
func cosh[T Float](x T) T     { return T(math.Cosh(float64(x))) }
func tanh[T Float](x T) T     { return T(math.Tanh(float64(x))) }
func asinh[T Float](x T) T    { return T(math.Asinh(float64(x))) }
func atanh[T Float](x T) T    { return T(math.Atanh(float64(x))) }
func erf[T Float](x T) T      { return T(math.Erf(float64(x))) }
func erfc[T Float](x T) T     { return T(math.Erfc(float64(x))) }

//nolint:revive // Keep the Rust Float method name required by the port contract.
func ln_gamma[T Float](x T) T {
	v, _ := math.Lgamma(float64(x))
	return T(v)
}

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite"}
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
}

func checkState[T Float](name string, s *State[T]) error {
	for _, v := range [6]T{s.R[0], s.R[1], s.R[2], s.V[0], s.V[1], s.V[2]} {
		if err := checkFinite(name, v); err != nil {
			return err
		}
	}
	return nil
}

func checkEncounter[T Float](e *Encounter[T]) error {
	if err := checkFinite("xm", e.Xm); err != nil {
		return err
	}
	if err := checkFinite("zm", e.Zm); err != nil {
		return err
	}
	if err := checkPositive("sxx", e.Sxx); err != nil {
		return err
	}
	if err := checkFinite("sxz", e.Sxz); err != nil {
		return err
	}
	if err := checkPositive("szz", e.Szz); err != nil {
		return err
	}
	if T(e.Sxx*e.Szz)-T(e.Sxz*e.Sxz) > 0 {
		return nil
	}
	return &InvalidInputError{Name: "sxz", Reason: "the covariance must be positive definite"}
}
