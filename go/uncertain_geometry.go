package conjunction

import "math"

// MultiUncertain is a vector result with its first-order uncertainty. Value is the bit-identical
// result of the plain call, flattened. Jacobian has one row per output and one column per input.
// Covariance is J S J^T for the full output covariance.
type MultiUncertain[T Float] struct {
	Value, StdDev []T
	Covariance    [][]T
	Jacobian      [][]T
	Warning       *Warning
}

type geomPost int

const (
	postNone geomPost = iota
	postClosest
	postFrame
	postZeroCorner
)

// geomSpec describes one geometry function: its input names, the size of each input group (the
// step of the central difference is 1e-6 of the largest input of the group) and its post step.
type geomSpec struct {
	names  []string
	chunks []int
	calc   func([]float64) ([]float64, error)
	post   geomPost
	freeze bool // zero output: derivative frozen at zero with a near_limit warning on miss
}

func vec3[T Float](v []T, at int) [3]T { return [3]T{v[at], v[at+1], v[at+2]} }

func stateAt[T Float](v []T, at int) State[T] {
	return State[T]{R: vec3(v, at), V: vec3(v, at+3)}
}

func covAt[T Float](v []T, at int) Cov3[T] {
	return Cov3[T]{Xx: v[at], Xy: v[at+1], Xz: v[at+2], Yy: v[at+3], Yz: v[at+4], Zz: v[at+5]}
}

func flatState[T Float](s State[T]) []T {
	return []T{s.R[0], s.R[1], s.R[2], s.V[0], s.V[1], s.V[2]}
}

func flatCov[T Float](c Cov3[T]) []T { return []T{c.Xx, c.Xy, c.Xz, c.Yy, c.Yz, c.Zz} }

func flatEncounter[T Float](e Encounter[T]) []T { return []T{e.Xm, e.Zm, e.Sxx, e.Sxz, e.Szz} }

func flatFrame[T Float](f Frame[T]) []T {
	return []T{f.X[0], f.X[1], f.X[2], f.Y[0], f.Y[1], f.Y[2], f.Z[0], f.Z[1], f.Z[2]}
}

func calcClosest[T Float](v []T) ([]T, error) {
	a, err := ClosestApproach(stateAt(v, 0), stateAt(v, 6))
	return []T{a.T, a.Miss, a.Speed}, err
}

func calcEncounterFrame[T Float](v []T) ([]T, error) {
	f, err := EncounterFrame(stateAt(v, 0), stateAt(v, 6))
	return flatFrame(f), err
}

func calcRtnFrame[T Float](v []T) ([]T, error) {
	f, err := RtnFrame(stateAt(v, 0))
	return flatFrame(f), err
}

func calcCovRtnToInertial[T Float](v []T) ([]T, error) {
	c, err := CovRtnToInertial(stateAt(v, 0), covAt(v, 6))
	return flatCov(c), err
}

func calcCovInertialToRtn[T Float](v []T) ([]T, error) {
	c, err := CovInertialToRtn(stateAt(v, 0), covAt(v, 6))
	return flatCov(c), err
}

func calcPlaneRtn[T Float](v []T) ([]T, error) {
	e, err := EncounterPlaneRtn(stateAt(v, 0), stateAt(v, 6), covAt(v, 12), covAt(v, 18))
	return flatEncounter(e), err
}

func calcPlane[T Float](v []T) ([]T, error) {
	e, err := EncounterPlane(stateAt(v, 0), stateAt(v, 6), covAt(v, 12), covAt(v, 18))
	return flatEncounter(e), err
}

func calcRelativeState[T Float](v []T) ([]T, error) {
	s, err := RelativeStateRtn(stateAt(v, 0), stateAt(v, 6))
	return flatState(s), err
}

func calcMissVector[T Float](v []T) ([]T, error) {
	m, err := MissVectorRtn(stateAt(v, 0), stateAt(v, 6))
	return m[:], err
}

func calcMahalanobis[T Float](v []T) ([]T, error) {
	d, err := Mahalanobis2d(Encounter[T]{Xm: v[0], Zm: v[1], Sxx: v[2], Sxz: v[3], Szz: v[4]})
	return []T{d}, err
}

func calcEntryExit[T Float](v []T) ([]T, error) {
	r, err := EllipsoidEntryExit(vec3(v, 0), vec3(v, 3), vec3(v, 6))
	return r[:], err
}

func calcDuration[T Float](v []T) ([]T, error) {
	d, err := EllipsoidDuration(vec3(v, 0), vec3(v, 3), vec3(v, 6))
	return []T{d}, err
}

var (
	state2Names   = []string{"r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z"}
	state1Names   = []string{"rx", "ry", "rz", "vx", "vy", "vz"}
	stateCovNames = []string{"rx", "ry", "rz", "vx", "vy", "vz", "xx", "xy", "xz", "yy", "yz", "zz"}
	planeNames    = []string{
		"r1x", "r1y", "r1z", "v1x", "v1y", "v1z", "r2x", "r2y", "r2z", "v2x", "v2y", "v2z",
		"c1xx", "c1xy", "c1xz", "c1yy", "c1yz", "c1zz", "c2xx", "c2xy", "c2xz", "c2yy", "c2yz", "c2zz",
	}
	ellipsoidNames = []string{"dr_x", "dr_y", "dr_z", "dv_x", "dv_y", "dv_z", "a", "b", "c"}
	enc5Names      = []string{"xm", "zm", "sxx", "sxz", "szz"}
)

func f64calc[T Float](calc func([]T) ([]T, error)) func([]float64) ([]float64, error) {
	return func(x []float64) ([]float64, error) {
		in := make([]T, len(x))
		for i, c := range x {
			in[i] = T(c)
		}
		out, err := calc(in)
		res := make([]float64, len(out))
		for i, c := range out {
			res[i] = float64(c)
		}
		return res, err
	}
}

var (
	closestSpec   = geomSpec{state2Names, []int{3, 3, 3, 3}, f64calc(calcClosest[float64]), postClosest, false}
	frameSpec     = geomSpec{state2Names, []int{3, 3, 3, 3}, f64calc(calcEncounterFrame[float64]), postFrame, false}
	rtnSpec       = geomSpec{state1Names, []int{3, 3}, f64calc(calcRtnFrame[float64]), postNone, false}
	toInertSpec   = geomSpec{stateCovNames, []int{3, 3, 6}, f64calc(calcCovRtnToInertial[float64]), postNone, false}
	toRtnSpec     = geomSpec{stateCovNames, []int{3, 3, 6}, f64calc(calcCovInertialToRtn[float64]), postNone, false}
	planeRtnSpec  = geomSpec{planeNames, []int{3, 3, 3, 3, 6, 6}, f64calc(calcPlaneRtn[float64]), postFrame, false}
	planeSpec     = geomSpec{planeNames, []int{3, 3, 3, 3, 6, 6}, f64calc(calcPlane[float64]), postFrame, false}
	relSpec       = geomSpec{state2Names, []int{3, 3, 3, 3}, f64calc(calcRelativeState[float64]), postNone, false}
	missVecSpec   = geomSpec{state2Names, []int{3, 3, 3, 3}, f64calc(calcMissVector[float64]), postNone, false}
	mahalSpec     = geomSpec{enc5Names, []int{1, 1, 1, 1, 1}, f64calc(calcMahalanobis[float64]), postZeroCorner, false}
	entryExitSpec = geomSpec{ellipsoidNames, []int{3, 3, 3}, f64calc(calcEntryExit[float64]), postNone, false}
	durationSpec  = geomSpec{ellipsoidNames, []int{3, 3, 3}, f64calc(calcDuration[float64]), postNone, true}
)

func geomScales(x []float64, chunks []int) []float64 {
	s := make([]float64, len(x))
	start := 0
	for _, n := range chunks {
		m := 0.0
		for _, c := range x[start : start+n] {
			m = math.Max(m, math.Abs(c))
		}
		if !(m > 0) || math.IsInf(m, 0) {
			m = 1
		}
		for i := start; i < start+n; i++ {
			s[i] = m
		}
		start += n
	}
	return s
}

func shifted(x []float64, i int, d float64) []float64 {
	y := append([]float64(nil), x...)
	y[i] += d
	return y
}

var errStencil = &UnavailableError{Reason: "an input has no finite derivative: the difference stencil leaves the domain"}

// geomJacobian is the five-point central difference of calc at a step of 1e-6 of the group maximum.
func geomJacobian(x, scale []float64, m int, calc func([]float64) ([]float64, error)) ([][]float64, error) {
	jac := make([][]float64, m)
	for r := range jac {
		jac[r] = make([]float64, len(x))
	}
	for i := range x {
		step := scale[i] * 1e-6
		var o [4][]float64
		for k, d := range [4]float64{step, -step, 2 * step, -2 * step} {
			out, err := calc(shifted(x, i, d))
			if err != nil {
				return nil, errStencil
			}
			o[k] = out
		}
		for r := range jac {
			jac[r][i] = (8*(o[0][r]-o[1][r]) - (o[2][r] - o[3][r])) / (12 * step)
		}
	}
	return jac, nil
}

// geomSlopes returns the Jacobian of spec.calc at x and the near-limit warning of the stencil.
func geomSlopes(x, u []float64, m int, spec geomSpec, frozen bool) ([][]float64, *Warning, error) {
	n := len(x)
	jac := make([][]float64, m)
	for r := range jac {
		jac[r] = make([]float64, n)
	}
	if frozen {
		return jac, &Warning{Kind: NearLimit, Input: "miss"}, nil
	}
	jac, err := geomJacobian(x, geomScales(x, spec.chunks), m, spec.calc)
	if err != nil {
		return nil, nil, err
	}
	for i, sigma := range u {
		if sigma > 0 && geomEdgeFails(spec, x, i, sigma) {
			return jac, &Warning{Kind: NearLimit, Input: spec.names[i]}, nil
		}
	}
	return jac, nil, nil
}

// geomEdgeFails reports whether spec.calc fails at two sigma on either side of input i.
func geomEdgeFails(spec geomSpec, x []float64, i int, sigma float64) bool {
	_, e1 := spec.calc(shifted(x, i, 2*sigma))
	_, e2 := spec.calc(shifted(x, i, -2*sigma))
	return e1 != nil || e2 != nil
}

// geomCovariance returns J D L L^T D J^T and whether all slopes and entries are finite.
func geomCovariance(jac [][]float64, u []float64, lower [][]float64) ([][]float64, bool) {
	m, n := len(jac), len(u)
	w := make([][]float64, m)
	for a := range w {
		w[a] = make([]float64, n)
		for j := range w[a] {
			for i := 0; i < n; i++ {
				w[a][j] += jac[a][i] * u[i] * lower[i][j]
			}
		}
	}
	cov := make([][]float64, m)
	finite := true
	for a := range cov {
		cov[a] = make([]float64, m)
		for b := range cov[a] {
			for j := 0; j < n; j++ {
				cov[a][b] += w[a][j] * w[b][j]
			}
			finite = finite && !math.IsNaN(cov[a][b]) && !math.IsInf(cov[a][b], 0)
		}
		for _, g := range jac[a] {
			finite = finite && !math.IsNaN(g) && !math.IsInf(g, 0)
		}
	}
	return cov, finite
}

func geomPropagate[V Float](values, devs []V, corr [][]V, spec geomSpec, calc func([]V) ([]V, error)) (MultiUncertain[V], error) {
	n := len(spec.names)
	if len(values) != n {
		return MultiUncertain[V]{}, &InvalidInputError{Name: "values", Reason: "must have one entry per input"}
	}
	if len(devs) != n {
		return MultiUncertain[V]{}, &InvalidInputError{Name: "std_dev", Reason: "must have one entry per input"}
	}
	nominal, err := calc(values)
	if err != nil {
		return MultiUncertain[V]{}, err
	}
	u, err := StdDevs(devs, spec.names)
	if err != nil {
		return MultiUncertain[V]{}, err
	}
	lower, err := Factor(corr, n)
	if err != nil {
		return MultiUncertain[V]{}, err
	}
	m := len(nominal)
	x := make([]float64, n)
	for i, c := range values {
		x[i] = float64(c)
	}
	frozen := false
	if spec.freeze {
		frozen = true
		for _, c := range nominal {
			if c != 0 {
				frozen = false
			}
		}
	}
	jac, warning, err := geomSlopes(x, u, m, spec, frozen)
	if err != nil {
		return MultiUncertain[V]{}, err
	}
	cov, finite := geomCovariance(jac, u, lower)
	if !finite {
		return MultiUncertain[V]{}, &UnavailableError{Reason: "an input has no finite derivative"}
	}
	out := MultiUncertain[V]{Value: nominal, StdDev: make([]V, m), Covariance: make([][]V, m), Jacobian: make([][]V, m), Warning: warning}
	for a := 0; a < m; a++ {
		out.StdDev[a] = V(math.Sqrt(math.Max(cov[a][a], 0)))
		out.Covariance[a] = make([]V, m)
		for b := range out.Covariance[a] {
			out.Covariance[a][b] = V(cov[a][b])
		}
		out.Jacobian[a] = make([]V, n)
		for i := range out.Jacobian[a] {
			out.Jacobian[a][i] = V(jac[a][i])
		}
	}
	return geomPost2(out, values, devs, corr, spec)
}

func geomMissWarning[V Float](out MultiUncertain[V], miss, sd V) MultiUncertain[V] {
	if out.Warning == nil && (miss == 0 || float64(miss) <= 2*float64(sd)) {
		out.Warning = &Warning{Kind: NearLimit, Input: "miss"}
	}
	return out
}

func geomPost2[V Float](out MultiUncertain[V], values, devs []V, corr [][]V, spec geomSpec) (MultiUncertain[V], error) {
	switch spec.post {
	case postNone:
		// no post step
	case postClosest:
		return geomMissWarning(out, out.Value[1], out.StdDev[1]), nil
	case postZeroCorner:
		zero := true
		for _, c := range out.Value {
			zero = zero && c == 0
		}
		if out.Warning == nil && zero {
			out.Warning = &Warning{Kind: NearLimit, Input: "xm"}
		}
	case postFrame:
		var sub [][]V
		if corr != nil {
			sub = make([][]V, 12)
			for i := range sub {
				sub[i] = corr[i][:12]
			}
		}
		c, err := geomPropagate(values[:12], devs[:12], sub, closestSpec, calcClosest[V])
		if err != nil {
			return MultiUncertain[V]{}, err
		}
		if c.Value[1] == 0 {
			return MultiUncertain[V]{}, &UnavailableError{Reason: "the miss is zero: the encounter x axis has no derivative"}
		}
		return geomMissWarning(out, c.Value[1], c.StdDev[1]), nil
	}
	return out, nil
}

func geomFromMeasured[V Float](in []Measured[V]) (values, devs []V) {
	values, devs = make([]V, len(in)), make([]V, len(in))
	for i, m := range in {
		values[i], devs[i] = m.Value, m.StdDev
	}
	return values, devs
}

func geomU[V Float](in []Measured[V], spec geomSpec, calc func([]V) ([]V, error)) (MultiUncertain[V], error) {
	values, devs := geomFromMeasured(in)
	return geomPropagate(values, devs, nil, spec, calc)
}

// Each U form takes the inputs flat, in the argument order of the plain function (a state is
// rx ry rz vx vy vz, a covariance is xx xy xz yy yz zz), as independent measured numbers. Each
// Propagate form takes values, std_devs and an optional correlation matrix in the same order.
// A wrong length gives an *InvalidInputError; a plain-call error is returned as is.

// ClosestApproachU returns ClosestApproach (t, miss, speed) with its uncertainty; 12 inputs.
func ClosestApproachU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, closestSpec, calcClosest[V])
}

// ClosestApproachPropagate is ClosestApproachU with std_devs and a correlation matrix.
func ClosestApproachPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, closestSpec, calcClosest[V])
}

// EncounterFrameU returns EncounterFrame (x, y, z axes, nine numbers) with its uncertainty; 12 inputs.
func EncounterFrameU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, frameSpec, calcEncounterFrame[V])
}

// EncounterFramePropagate is EncounterFrameU with std_devs and a correlation matrix.
func EncounterFramePropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, frameSpec, calcEncounterFrame[V])
}

// RtnFrameU returns RtnFrame (nine numbers) with its uncertainty; 6 inputs.
func RtnFrameU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, rtnSpec, calcRtnFrame[V])
}

// RtnFramePropagate is RtnFrameU with std_devs and a correlation matrix.
func RtnFramePropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, rtnSpec, calcRtnFrame[V])
}

// CovRtnToInertialU returns CovRtnToInertial (six numbers) with its uncertainty; 12 inputs.
func CovRtnToInertialU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, toInertSpec, calcCovRtnToInertial[V])
}

// CovRtnToInertialPropagate is CovRtnToInertialU with std_devs and a correlation matrix.
func CovRtnToInertialPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, toInertSpec, calcCovRtnToInertial[V])
}

// CovInertialToRtnU returns CovInertialToRtn (six numbers) with its uncertainty; 12 inputs.
func CovInertialToRtnU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, toRtnSpec, calcCovInertialToRtn[V])
}

// CovInertialToRtnPropagate is CovInertialToRtnU with std_devs and a correlation matrix.
func CovInertialToRtnPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, toRtnSpec, calcCovInertialToRtn[V])
}

// EncounterPlaneRtnU returns EncounterPlaneRtn (xm zm sxx sxz szz) with its uncertainty; 24 inputs.
func EncounterPlaneRtnU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, planeRtnSpec, calcPlaneRtn[V])
}

// EncounterPlaneRtnPropagate is EncounterPlaneRtnU with std_devs and a correlation matrix.
func EncounterPlaneRtnPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, planeRtnSpec, calcPlaneRtn[V])
}

// EncounterPlaneU returns EncounterPlane (xm zm sxx sxz szz) with its uncertainty; 24 inputs.
func EncounterPlaneU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, planeSpec, calcPlane[V])
}

// EncounterPlanePropagate is EncounterPlaneU with std_devs and a correlation matrix.
func EncounterPlanePropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, planeSpec, calcPlane[V])
}

// RelativeStateRtnU returns RelativeStateRtn (six numbers) with its uncertainty; 12 inputs.
func RelativeStateRtnU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, relSpec, calcRelativeState[V])
}

// RelativeStateRtnPropagate is RelativeStateRtnU with std_devs and a correlation matrix.
func RelativeStateRtnPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, relSpec, calcRelativeState[V])
}

// MissVectorRtnU returns MissVectorRtn (three numbers) with its uncertainty; 12 inputs.
func MissVectorRtnU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, missVecSpec, calcMissVector[V])
}

// MissVectorRtnPropagate is MissVectorRtnU with std_devs and a correlation matrix.
func MissVectorRtnPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, missVecSpec, calcMissVector[V])
}

// Mahalanobis2dU returns Mahalanobis2d with its uncertainty; 5 inputs xm zm sxx sxz szz.
func Mahalanobis2dU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, mahalSpec, calcMahalanobis[V])
}

// Mahalanobis2dPropagate is Mahalanobis2dU with std_devs and a correlation matrix.
func Mahalanobis2dPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, mahalSpec, calcMahalanobis[V])
}

// EllipsoidEntryExitU returns EllipsoidEntryExit (two times) with its uncertainty; 9 inputs dr dv axes.
func EllipsoidEntryExitU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, entryExitSpec, calcEntryExit[V])
}

// EllipsoidEntryExitPropagate is EllipsoidEntryExitU with std_devs and a correlation matrix.
func EllipsoidEntryExitPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, entryExitSpec, calcEntryExit[V])
}

// EllipsoidDurationU returns EllipsoidDuration with its uncertainty; 9 inputs dr dv axes.
func EllipsoidDurationU[V Float](in []Measured[V]) (MultiUncertain[V], error) {
	return geomU(in, durationSpec, calcDuration[V])
}

// EllipsoidDurationPropagate is EllipsoidDurationU with std_devs and a correlation matrix.
func EllipsoidDurationPropagate[V Float](values, stdDevs []V, corr [][]V) (MultiUncertain[V], error) {
	return geomPropagate(values, stdDevs, corr, durationSpec, calcDuration[V])
}
