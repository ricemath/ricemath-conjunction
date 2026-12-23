package conjunction

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

// Scenario: Independent inputs (tests/features/go_uncertainty_core.feature).
func TestUncertainIndependentInputs(t *testing.T) {
	g := []float64{2, -3, 0.5}
	devs := []float64{0.1, 0.2, 0.4}
	want := math.Sqrt(0.04 + 0.36 + 0.04)
	omitted := must[Uncertain[float64]](t)(Propagate(1.0, g, devs, nil, nil, nil))
	identity := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	explicit := must[Uncertain[float64]](t)(Propagate(1.0, g, devs, identity, nil, nil))
	check(t, near(omitted.StdDev, want) && near(explicit.StdDev, want), omitted.StdDev, explicit.StdDev)
	check(t, omitted.Gradient[1] == -3 && omitted.Warning == nil && omitted.Err == nil)
}

// Scenario: Correlated and exact inputs.
func TestUncertainCorrelatedAndExact(t *testing.T) {
	g := []float64{1, 2, 3}
	devs := []float64{0.5, 0, 0.25}
	corr := [][]float64{{1, 0.3, -0.4}, {0.3, 1, 0.2}, {-0.4, 0.2, 1}}
	variance := 0.0
	for i := range g {
		for j := range g {
			variance += g[i] * g[j] * devs[i] * devs[j] * corr[i][j]
		}
	}
	r := must[Uncertain[float64]](t)(Propagate(0.0, g, devs, corr, nil, nil))
	check(t, near(r.StdDev, math.Sqrt(variance)), r.StdDev, math.Sqrt(variance))
	exact := must[Uncertain[float64]](t)(Propagate(0.0, g, []float64{0, 0, 0}, corr, nil, nil))
	check(t, exact.StdDev == 0 && exact.Gradient[2] == 3)
	_, err := Propagate(0.0, g, devs, [][]float64{{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}}, nil, nil)
	var bad *BadCorrelationError
	check(t, errors.As(err, &bad) && errors.Is(err, ErrInvalidInput), err)
	_, err = Propagate(0.0, []float64{1, 1}, []float64{1, 1}, [][]float64{{1, 1.5}, {1.5, 1}}, nil, nil)
	check(t, errors.As(err, &bad), err)
	_, err = Propagate(0.0, []float64{1, 1}, []float64{1, 1}, [][]float64{{1, -1, 0}, {-1, 1, 0}}, nil, nil)
	check(t, errors.As(err, &bad), err)
}

// Scenario: Invalid standard deviation.
func TestUncertainInvalidStdDev(t *testing.T) {
	for _, u := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1.0, u)
		var in *InvalidInputError
		check(t, errors.As(err, &in) && in.Name == "std_dev" && errors.Is(err, ErrInvalidInput), err)
		_, err = Propagate(1.0, []float64{1}, []float64{u}, nil, []string{"x"}, nil)
		check(t, errors.As(err, &in) && in.Name == "std_dev" && strings.Contains(in.Reason, "x"), err)
	}
	m := must[Measured[float64]](t)(NewMeasured(2.0, 0.5))
	check(t, m.Value == 2 && m.StdDev == 0.5 && Exact(3.0).StdDev == 0)
	_, err := NewMeasured(float32(1), float32(math.NaN()))
	check(t, err != nil)
}

// Scenario: Range warning.
func TestUncertainRangeWarning(t *testing.T) {
	limits := []Limit{{Name: "q", Lo: 0, Hi: 1}}
	w, err := CheckRange(limits, []float64{0.9}, []float64{0.1})
	check(t, err == nil && w != nil && w.Kind == NearLimit && w.Input == "q")
	r := must[Uncertain[float64]](t)(Propagate(1.0, []float64{1}, []float64{0.1}, nil, nil, w))
	check(t, r.Warning != nil && r.Warning.Input == "q" && r.Err == nil)
	check(t, r.String() == "1 +/- 0.1 (warning: near_limit: q)", r.String())
	w, err = CheckRange(limits, []float64{0.5}, []float64{0.1})
	check(t, err == nil && w == nil)
	w, err = CheckRange(limits, []float64{1}, []float64{0})
	check(t, err == nil && w == nil)
}

// Scenario: Invalid nominal input; matches the plain call.
func TestUncertainInvalidNominal(t *testing.T) {
	_, plain := NormalQuantile(1.5)
	var want *InvalidInputError
	check(t, errors.As(plain, &want))
	_, err := CheckRange([]Limit{{Name: want.Name, Lo: 0, Hi: 1}}, []float64{1.5}, []float64{0.1})
	var got *InvalidInputError
	check(t, errors.As(err, &got) && got.Name == want.Name && errors.Is(err, ErrInvalidInput), err)
	_, err = CheckRange([]Limit{{Name: "p", Lo: 0, Hi: 1}}, []float64{math.NaN()}, []float64{0})
	check(t, errors.As(err, &got))
}

func seamCase(step float64, u float64) Uncertain[float64] {
	// Two inputs linked by correlation 1; the seam decider is x0.
	seams := []Seam{{
		Name: "x0", Decider: 1, DeciderGradient: []float64{1, 0}, Boundary: 1,
		Sides: [2]Side{{Gradient: []float64{1, 1}, Step: step}, {Gradient: []float64{3, 1}, Step: step}},
	}}
	corr := [][]float64{{1, 1}, {1, 1}}
	r, err := PropagateSeams(0.0, []float64{1, 1}, seams, []float64{u, u}, corr, []string{"x0", "x1"})
	if err != nil {
		panic(err)
	}
	return r
}

// Scenario: Corner with linked inputs.
func TestUncertainSeamCorner(t *testing.T) {
	u := 0.1
	step := 0.001 * 0.4 // below 0.01 times the largest side deviation 0.4
	r := seamCase(step, u)
	maxU := 4 * u
	check(t, r.Err == nil && r.Warning != nil && r.Warning.Kind == NearLimit, r)
	check(t, near(r.StdDev, maxU+step), r.StdDev, maxU+step)
	check(t, near(r.Gradient[0], 3*(1+step/maxU)), r.Gradient)
	// Exact inputs: the seam is hit exactly, no division by zero, no scaling.
	e := seamCase(0, 0)
	check(t, e.Err == nil && e.Warning != nil && e.StdDev == 0 && e.Gradient[0] == 3 && !math.IsNaN(e.StdDev), e)
	// A seam far from its decider has no effect.
	far := []Seam{{
		Name: "x0", Decider: 5, DeciderGradient: []float64{1}, Boundary: 1,
		Sides: [2]Side{{Gradient: []float64{9}}, {Gradient: []float64{9}}},
	}}
	f := must[Uncertain[float64]](t)(PropagateSeams(0.0, []float64{2}, far, []float64{0.1}, nil, nil))
	check(t, f.Warning == nil && near(f.StdDev, 0.2))
	// Two near seams: all four combinations are compared.
	two := []Seam{
		{Name: "a", Decider: 0, DeciderGradient: []float64{1, 0}, Boundary: 0, Sides: [2]Side{{Gradient: []float64{1, 0}}, {Gradient: []float64{2, 0}}}},
		{Name: "b", Decider: 0, DeciderGradient: []float64{0, 1}, Boundary: 0, Sides: [2]Side{{Gradient: []float64{1, 1}}, {Gradient: []float64{1, 5}}}},
	}
	m := must[Uncertain[float64]](t)(PropagateSeams(0.0, []float64{1, 1}, two, []float64{1, 1}, nil, nil))
	check(t, m.Gradient[0] == 2 && m.Gradient[1] == 4 && m.Warning.Input == "a", m)
}

// Scenario: Jump across a seam.
func TestUncertainSeamJump(t *testing.T) {
	r := seamCase(0.05, 0.1)
	check(t, r.Err != nil && math.IsNaN(r.Value) && math.IsNaN(r.StdDev) && errors.Is(r.Err, ErrUnavailable), r)
	var un *UnavailableError
	check(t, errors.As(r.Err, &un) && strings.Contains(r.String(), "unavailable"))
	ok := must[Uncertain[float64]](t)(Propagate(1.0, []float64{1}, []float64{0.1}, nil, nil, nil))
	check(t, AnyUsable(r, ok) == nil)
	err := AnyUsable(r, r)
	check(t, errors.Is(err, ErrUnavailable), err)
	check(t, AnyUsable[float64]() != nil)
	// Exact inputs with a nonzero step cannot be scaled: also unavailable.
	check(t, seamCase(1e-9, 0).Err != nil)
	_, err = Propagate(1.0, []float64{math.Inf(1)}, []float64{1}, nil, nil, nil)
	check(t, errors.Is(err, ErrUnavailable), err)
}

// Scenario: float32 outputs are rounded from float64 calculations.
func TestUncertainFloat32(t *testing.T) {
	r := must[Uncertain[float32]](t)(Propagate(float32(1), []float64{1}, []float32{0.5}, nil, nil, nil))
	check(t, r.StdDev == 0.5 && r.Gradient[0] == 1)
}
