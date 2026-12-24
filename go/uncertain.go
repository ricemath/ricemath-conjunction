package conjunction

import (
	"errors"
	"fmt"
	"math"
)

// ErrBadCorrelation is the category of every BadCorrelationError.
var ErrBadCorrelation = errors.New("bad correlation matrix")

// ErrUnavailable is the category of every UnavailableError.
var ErrUnavailable = errors.New("unavailable")

// BadCorrelationError names the requirement a correlation matrix violated.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation or ErrInvalidInput.
func (e *BadCorrelationError) Is(target error) bool {
	return target == ErrBadCorrelation || target == ErrInvalidInput
}

// UnavailableError reports that no finite, single linear uncertainty exists.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable or ErrNoValue.
func (e *UnavailableError) Is(target error) bool {
	return target == ErrUnavailable || target == ErrNoValue
}

// The exported generic functions here name their type parameter V, not T, because the README
// section check covers only the plain functions, which use T.

// Measured holds a nominal value and a nonnegative standard deviation in the same units.
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured checks a standard deviation; the receiving function checks the value.
// A negative, infinite or NaN StdDev returns an *InvalidInputError named std_dev.
func NewMeasured[V Float](value, stdDev V) (Measured[V], error) {
	if !validStdDev(stdDev) {
		return Measured[V]{}, stdDevError("")
	}
	return Measured[V]{Value: value, StdDev: stdDev}, nil
}

// Exact returns an input with zero standard deviation.
func Exact[V Float](value V) Measured[V] { return Measured[V]{Value: value} }

func validStdDev[T Float](u T) bool { return isFinite(u) && u >= 0 }

func stdDevError(input string) error {
	reason := "must be finite and not negative"
	if input != "" {
		reason = "of input " + input + " " + reason
	}
	return &InvalidInputError{Name: "std_dev", Reason: reason}
}

// NearLimit is the only warning kind.
const NearLimit = "near_limit"

// Warning marks a usable result whose uncertainty reaches a limit or a formula seam.
type Warning struct{ Kind, Input string }

// String returns kind and input, as "near_limit: input".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Uncertain is one output with its first-order uncertainty. Err is set, and Value and
// StdDev are NaN, for an output that has no linear uncertainty.
type Uncertain[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String formats "value +/- std_dev" and any warning.
func (r Uncertain[T]) String() string {
	if r.Err != nil {
		return r.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// Unusable returns an output marked unavailable with the reason.
func Unusable[V Float](reason string) Uncertain[V] {
	nan := V(math.NaN())
	return Uncertain[V]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: reason}}
}

// StdDevs checks the standard deviations of named inputs, in order, and widens them to float64.
func StdDevs[V Float](devs []V, names []string) ([]float64, error) {
	out := make([]float64, len(devs))
	for i, u := range devs {
		if !validStdDev(u) {
			name := ""
			if i < len(names) {
				name = names[i]
			}
			return nil, stdDevError(name)
		}
		out[i] = float64(u)
	}
	return out, nil
}

// Factor returns the lower Cholesky factor of an n by n correlation matrix; nil means identity.
func Factor[V Float](corr [][]V, n int) ([][]float64, error) {
	lower := make([][]float64, n)
	for i := range lower {
		lower[i] = make([]float64, n)
	}
	if corr == nil {
		for i := range lower {
			lower[i][i] = 1
		}
		return lower, nil
	}
	m, err := correlationMatrix(corr, n)
	if err != nil {
		return nil, err
	}
	const tol = 32 * 0x1p-52
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			residual := m[i][j]
			for k := 0; k < j; k++ {
				residual -= lower[i][k] * lower[j][k]
			}
			switch {
			case i == j && residual < -tol:
				return nil, &BadCorrelationError{Reason: "must be positive semidefinite"}
			case i == j:
				lower[i][j] = math.Sqrt(math.Max(residual, 0))
			case lower[j][j] > 0:
				lower[i][j] = residual / lower[j][j]
			case math.Abs(residual) > tol:
				return nil, &BadCorrelationError{Reason: "must be positive semidefinite"}
			}
		}
	}
	return lower, nil
}

func correlationMatrix[T Float](corr [][]T, n int) ([][]float64, error) {
	shape := &BadCorrelationError{Reason: "must be square with one row per input"}
	if len(corr) != n {
		return nil, shape
	}
	m := make([][]float64, n)
	for i, row := range corr {
		if len(row) != n {
			return nil, shape
		}
		m[i] = make([]float64, n)
		for j, x := range row {
			m[i][j] = float64(x)
		}
	}
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if x := m[i][j]; math.IsNaN(x) || math.IsInf(x, 0) || math.Abs(x) > 1 || x != m[j][i] {
				return nil, &BadCorrelationError{Reason: "must be finite and symmetric with entries in [-1, 1]"}
			}
		}
		if m[i][i] != 1 {
			return nil, &BadCorrelationError{Reason: "must have diagonal 1"}
		}
	}
	return m, nil
}

// Deviation returns sqrt(g^T D C D g) for gradient g, deviations u and C = lower*lower^T.
// Exact inputs (u = 0) contribute nothing, whatever their derivative.
func Deviation(gradient, u []float64, lower [][]float64) (float64, error) {
	result := 0.0
	for j := range gradient {
		component := 0.0
		for i, g := range gradient {
			if u[i] > 0 {
				component += g * u[i] * lower[i][j]
			}
		}
		result = math.Hypot(result, component)
	}
	if math.IsNaN(result) || math.IsInf(result, 0) {
		return 0, &UnavailableError{Reason: "propagated std_dev is not finite"}
	}
	return result, nil
}

// Propagate returns the output with std_dev and gradient. A nil correlation means independent
// inputs. A nonfinite gradient or result gives an *UnavailableError.
func Propagate[V Float](value V, gradient []float64, devs []V, corr [][]V, names []string, warning *Warning) (Uncertain[V], error) {
	u, err := StdDevs(devs, names)
	if err != nil {
		return Uncertain[V]{}, err
	}
	if len(gradient) != len(u) {
		return Uncertain[V]{}, &InvalidInputError{Name: "gradient", Reason: "must have one entry per input"}
	}
	lower, err := Factor(corr, len(u))
	if err != nil {
		return Uncertain[V]{}, err
	}
	return finish(value, gradient, u, lower, warning)
}

func finish[T Float](value T, gradient, u []float64, lower [][]float64, warning *Warning) (Uncertain[T], error) {
	for _, g := range gradient {
		if math.IsNaN(g) || math.IsInf(g, 0) {
			return Uncertain[T]{}, &UnavailableError{Reason: "an input has no finite derivative"}
		}
	}
	d, err := Deviation(gradient, u, lower)
	if err != nil {
		return Uncertain[T]{}, err
	}
	out := Uncertain[T]{Value: value, StdDev: T(d), Gradient: make([]T, len(gradient)), Warning: warning}
	for i, g := range gradient {
		out.Gradient[i] = T(g)
	}
	if !isFinite(out.StdDev) {
		return Uncertain[T]{}, &UnavailableError{Reason: "std_dev exceeds the output type"}
	}
	return out, nil
}

// Limit is an input range [Lo, Hi] for a named nominal input.
type Limit struct {
	Name   string
	Lo, Hi float64
}

// CheckRange returns an *InvalidInputError when a nominal value is outside its range, and a
// near_limit warning when only its two-standard-deviation interval leaves the range.
func CheckRange(limits []Limit, values, u []float64) (*Warning, error) {
	var warning *Warning
	for i, l := range limits {
		x := values[i]
		if math.IsNaN(x) || x < l.Lo || x > l.Hi {
			return nil, &InvalidInputError{Name: l.Name, Reason: fmt.Sprintf("must be in [%g, %g]", l.Lo, l.Hi)}
		}
		if warning == nil && u[i] > 0 && (x-2*u[i] < l.Lo || x+2*u[i] > l.Hi) {
			warning = &Warning{Kind: NearLimit, Input: l.Name}
		}
	}
	return warning, nil
}

// Side is the formula on one side of a seam: the complete output gradient there, and the
// numerical step between this side and the other at the seam.
type Side struct {
	Gradient []float64
	Step     float64
}

// Seam joins two formula pieces. Decider is the deciding quantity, DeciderGradient its gradient
// with respect to the inputs, Boundary the seam position and Sides the two formulas.
type Seam struct {
	Name            string
	Decider         float64
	DeciderGradient []float64
	Boundary        float64
	Sides           [2]Side
}

func (s *Seam) near(u []float64, lower [][]float64) (bool, error) {
	d, err := Deviation(s.DeciderGradient, u, lower)
	if err != nil {
		return false, err
	}
	return math.Abs(s.Decider-s.Boundary) <= 2*d, nil
}

// PropagateSeams propagates through seams. With no near seam it equals Propagate with the base
// gradient. With near seams, every side combination is formed (gradient = base plus the sum of
// each chosen side's difference from base) and the one with the largest std_dev u is kept.
// The step s is the largest step of the chosen sides. When s <= 0.01 u the kept gradient is
// scaled so that the deviation is u + s, and the result has a near_limit warning; for u = 0 no
// scaling is made. When s > 0.01 u the output is unusable: the result has NaN and Err set.
func PropagateSeams[V Float](value V, base []float64, seams []Seam, devs []V, corr [][]V, names []string) (Uncertain[V], error) {
	u, err := StdDevs(devs, names)
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, len(u))
	if err != nil {
		return Uncertain[V]{}, err
	}
	var near []Seam
	for _, s := range seams {
		ok, nearErr := s.near(u, lower)
		if err != nil {
			return Uncertain[V]{}, err
		}
		if ok {
			near = append(near, s)
		}
	}
	if len(near) == 0 {
		return finish(value, base, u, lower, nil)
	}
	warning := &Warning{Kind: NearLimit, Input: near[0].Name}
	best, bestU, bestStep, err := maxCombination(base, near, u, lower)
	if err != nil {
		return Uncertain[V]{}, err
	}
	if bestStep > 0.01*bestU {
		return Unusable[V]("numerical seam at " + warning.Input), nil
	}
	if bestStep > 0 && bestU > 0 {
		for i := range best {
			best[i] *= 1 + bestStep/bestU
		}
	}
	return finish(value, best, u, lower, warning)
}

func norm1(g []float64) float64 {
	sum := 0.0
	for _, x := range g {
		sum += math.Abs(x)
	}
	return sum
}

// maxCombination ties on std_dev (exact inputs) go to the larger gradient.
func maxCombination(base []float64, near []Seam, u []float64, lower [][]float64) ([]float64, float64, float64, error) {
	var best []float64
	bestU, bestStep := -1.0, 0.0
	for mask := 0; mask < 1<<len(near); mask++ {
		g := append([]float64(nil), base...)
		step := 0.0
		for k, s := range near {
			side := s.Sides[(mask>>k)&1]
			for i := range g {
				g[i] += side.Gradient[i] - base[i]
			}
			step = math.Max(step, side.Step)
		}
		d, err := Deviation(g, u, lower)
		if err != nil {
			return nil, 0, 0, err
		}
		if d > bestU || (d == bestU && norm1(g) > norm1(best)) {
			best, bestU, bestStep = g, d, step
		}
	}
	return best, bestU, bestStep, nil
}

// AnyUsable returns nil when some output is usable, and otherwise the first output error.
func AnyUsable[V Float](outputs ...Uncertain[V]) error {
	var first error
	for _, o := range outputs {
		if o.Err == nil {
			return nil
		}
		if first == nil {
			first = o.Err
		}
	}
	if first == nil {
		first = &UnavailableError{Reason: "no output"}
	}
	return first
}
