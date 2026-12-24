package conjunction

import "math"

const noSlope = "an input has no finite derivative"

// PcMaxUncertain holds the uncertain Pc and k outputs of the PcMax functions.
type PcMaxUncertain[V Float] struct{ Pc, K Uncertain[V] }

// PairUncertain holds the two uncertain outputs of a function that returns a pair.
type PairUncertain[V Float] struct{ Lo, Hi Uncertain[V] }

type pole int

const (
	poleNone pole = iota
	poleRho
	poleQ
)

type alfanoCtx struct {
	u                      []float64
	lower                  [][]float64
	anyU, exactOK, blocked bool
	warning                *Warning
	det, q, rho, s1, s2    float64
	ds, dq, drho, ds1, ds2 []float64
}

func alfanoValues[V Float](v []V) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

func alfanoEncounter[V Float](v []V) Encounter[V] {
	return Encounter[V]{Xm: v[0], Zm: v[1], Sxx: v[2], Sxz: v[3], Szz: v[4]}
}

func newAlfanoCtx[V Float](values, devs []V, corr [][]V, exactOK, eigen bool, p pole) (*alfanoCtx, error) {
	u, err := StdDevs(devs, []string{"xm", "zm", "sxx", "sxz", "szz", "r"})
	if err != nil {
		return nil, err
	}
	lower, err := Factor(corr, 6)
	if err != nil {
		return nil, err
	}
	v := alfanoValues(values)
	xm, zm, sxx, sxz, szz, r := v[0], v[1], v[2], v[3], v[4], v[5]
	c := &alfanoCtx{u: u, lower: lower, exactOK: exactOK}
	c.det = sxx*szz - sxz*sxz
	c.q = xm*xm*szz - 2*xm*zm*sxz + zm*zm*sxx
	c.ds = []float64{0, 0, szz, -2 * sxz, sxx, 0}
	c.dq = []float64{2 * (xm*szz - zm*sxz), 2 * (zm*sxx - xm*sxz), zm * zm, -2 * xm * zm, xm * xm, 0}
	for _, x := range u {
		c.anyU = c.anyU || x > 0
	}
	c.rho = math.Hypot(xm, zm)
	c.drho = make([]float64, 6)
	if c.rho > 0 {
		c.drho[0], c.drho[1] = xm/c.rho, zm/c.rho
	}
	h := 0.5 * (sxx - szz)
	s := math.Hypot(h, sxz)
	m := sxx/2 + szz/2
	gh, gz := 0.0, 0.0
	if s > 0 {
		gh, gz = h/s, sxz/s
	}
	dl1 := []float64{0, 0, 0.5 + 0.5*gh, gz, 0.5 - 0.5*gh, 0}
	dl2 := []float64{0, 0, 0.5 - 0.5*gh, -gz, 0.5 + 0.5*gh, 0}
	c.s1, c.s2 = math.Sqrt(m+s), math.Sqrt(m-s)
	c.ds1, c.ds2 = make([]float64, 6), make([]float64, 6)
	for i := range dl1 {
		c.ds1[i], c.ds2[i] = dl1[i]/(2*c.s1), dl2[i]/(2*c.s2)
	}
	c.blocked = eigen && s == 0 && (c.anyU || !exactOK)
	nearIso := eigen && s > 0 && s <= 2*math.Hypot(u[2]/2+u[4]/2, u[3])
	c.warning = c.pickWarning(r, nearIso, p, lower)
	return c, nil
}

// pickWarning returns the first warning that applies: r, the isotropic seam, then the miss pole.
func (c *alfanoCtx) pickWarning(r float64, nearIso bool, p pole, lower [][]float64) *Warning {
	u := c.u
	switch {
	case u[5] > 0 && r-2*u[5] <= 0:
		return &Warning{Kind: NearLimit, Input: "r"}
	case c.anyU && nearIso:
		return &Warning{Kind: NearLimit, Input: "sxz"}
	case !c.anyU || p == poleNone:
		return nil
	}
	at, sd := c.rho, math.Hypot(u[0], u[1])
	if p == poleQ {
		at = c.q
		var devErr error
		sd, devErr = Deviation(c.dq, u, lower)
		if devErr != nil {
			sd = 0 // an unusable deviation counts as 0, as before
		}
	}
	if at <= 2*sd {
		return &Warning{Kind: NearLimit, Input: "xm"}
	}
	return nil
}

func exactResult[V Float](value V, n int) Uncertain[V] {
	return Uncertain[V]{Value: value, Gradient: make([]V, n)}
}

func alfanoField[V Float](c *alfanoCtx, value V, g []float64) Uncertain[V] {
	if c.blocked {
		return Unusable[V]("no single slope where sxx = szz and sxz = 0")
	}
	if c.exactOK && !c.anyU {
		return exactResult(value, len(g))
	}
	out, err := finish(value, g, c.u, c.lower, c.warning)
	if err != nil {
		return Unusable[V](noSlope)
	}
	return out
}

func grad6(f func(i int) float64) []float64 {
	g := make([]float64, 6)
	for i := range g {
		g[i] = f(i)
	}
	return g
}

func dr(i int, r float64) float64 {
	if i == 5 {
		return 2 / r
	}
	return 0
}

func maxSmallRadiusUncertain[V Float](values, devs []V, corr [][]V, exactOK bool) (PcMaxUncertain[V], error) {
	if err := propagateShape(values, devs, 6); err != nil {
		return PcMaxUncertain[V]{}, err
	}
	m, err := PcMaxSmallRadius(alfanoEncounter(values), values[5])
	if err != nil {
		return PcMaxUncertain[V]{}, err
	}
	c, err := newAlfanoCtx(values, devs, corr, exactOK, false, poleQ)
	if err != nil {
		return PcMaxUncertain[V]{}, err
	}
	r, pc, k := float64(values[5]), float64(m.Pc), float64(m.K)
	gp := grad6(func(i int) float64 { return pc * (dr(i, r) + c.ds[i]/(2*c.det) - c.dq[i]/c.q) })
	gk := grad6(func(i int) float64 { return 0.5 * k * (c.dq[i]/c.q - c.ds[i]/c.det) })
	return PcMaxUncertain[V]{Pc: alfanoField(c, m.Pc, gp), K: alfanoField(c, m.K, gk)}, nil
}

func majorUncertain[V Float](values, devs []V, corr [][]V, exactOK, scale bool) (PcMaxUncertain[V], error) {
	if err := propagateShape(values, devs, 6); err != nil {
		return PcMaxUncertain[V]{}, err
	}
	var m PcMax[V]
	var err error
	if scale {
		m, err = PcMaxOrientationScale(alfanoEncounter(values), values[5])
	} else {
		m, err = PcMaxMajorAxis(alfanoEncounter(values), values[5])
	}
	if err != nil {
		return PcMaxUncertain[V]{}, err
	}
	c, err := newAlfanoCtx(values, devs, corr, exactOK, true, poleRho)
	if err != nil {
		return PcMaxUncertain[V]{}, err
	}
	r, pc, k := float64(values[5]), float64(m.Pc), float64(m.K)
	gp := grad6(func(i int) float64 {
		if scale {
			return pc * (dr(i, r) - 2*c.drho[i]/c.rho + c.ds1[i]/c.s1 - c.ds2[i]/c.s2)
		}
		return pc * (dr(i, r) - c.drho[i]/c.rho - c.ds2[i]/c.s2)
	})
	gk := grad6(func(i int) float64 { return k * (c.drho[i]/c.rho - c.ds1[i]/c.s1) })
	return PcMaxUncertain[V]{Pc: alfanoField(c, m.Pc, gp), K: alfanoField(c, m.K, gk)}, nil
}

func boundsUncertain[V Float](values, devs []V, corr [][]V, exactOK bool) (PairUncertain[V], error) {
	if err := propagateShape(values, devs, 6); err != nil {
		return PairUncertain[V]{}, err
	}
	b, err := PcOrientationBounds(alfanoEncounter(values), values[5])
	if err != nil {
		return PairUncertain[V]{}, err
	}
	c, err := newAlfanoCtx(values, devs, corr, exactOK, true, poleNone)
	if err != nil {
		return PairUncertain[V]{}, err
	}
	r := float64(values[5])
	// value = r^2 exp(-rho^2 / (2 s^2)) / (2 s s_other)
	side := func(value V, s, other float64, dsSide, dsOther []float64) Uncertain[V] {
		g := grad6(func(i int) float64 {
			l := dr(i, r) - dsSide[i]/s - dsOther[i]/other +
				(c.rho*c.rho/(s*s))*(dsSide[i]/s) - c.rho*c.drho[i]/(s*s)
			return float64(value) * l
		})
		return alfanoField(c, value, g)
	}
	// lo uses the minor deviation in the exponent, hi the major one.
	return PairUncertain[V]{Lo: side(b[0], c.s2, c.s1, c.ds2, c.ds1), Hi: side(b[1], c.s1, c.s2, c.ds1, c.ds2)}, nil
}

func scaledUncertain[V Float](values, devs []V, corr [][]V) (Uncertain[V], error) {
	names := []string{"xm", "zm", "sxx", "sxz", "szz", "r", "k"}
	if err := propagateShape(values, devs, 7); err != nil {
		return Uncertain[V]{}, err
	}
	u, err := StdDevs(devs, names)
	if err != nil {
		return Uncertain[V]{}, err
	}
	lower, err := Factor(corr, 7)
	if err != nil {
		return Uncertain[V]{}, err
	}
	nominal, err := PcSmallRadiusScaled(alfanoEncounter(values), values[5], values[6])
	if err != nil {
		return Uncertain[V]{}, err
	}
	v := alfanoValues(values)
	xm, zm, sxx, sxz, szz, r, k := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	det := sxx*szz - sxz*sxz
	q := xm*xm*szz - 2*xm*zm*sxz + zm*zm*sxx
	ds := []float64{0, 0, szz, -2 * sxz, sxx, 0, 0}
	dq := []float64{2 * (xm*szz - zm*sxz), 2 * (zm*sxx - xm*sxz), zm * zm, -2 * xm * zm, xm * xm, 0, 0}
	k2 := k * k
	x := 0.5 * q / (det * k2)
	y := r * r / (2 * k2 * math.Sqrt(det))
	w := math.Exp(-x)
	gradient := make([]float64, 7)
	for i := range gradient {
		switch i {
		case 5:
			gradient[i] = w * y * 2 / r
		case 6:
			gradient[i] = w * y * (-2 + 2*x) / k
		default:
			gx := 0.5 * (dq[i] - q/det*ds[i]) / (det * k2)
			gy := -y * ds[i] / (2 * det)
			gradient[i] = w * (gy - y*gx)
		}
	}
	var warning *Warning
	for i := 5; i < 7; i++ {
		if warning == nil && u[i] > 0 && v[i]-2*u[i] <= 0 {
			warning = &Warning{Kind: NearLimit, Input: names[i]}
		}
	}
	return finish(nominal, gradient, u, lower, warning)
}

// dilutionSlopes returns the gradient of a scale k with respect to the seven inputs, and the gradient
// of ln(pmax / threshold), which decides the warning near the maximum.
func dilutionSlopes(v []float64) (grad func(float64) []float64, gl []float64) {
	xm, zm, sxx, sxz, szz, r, th := v[0], v[1], v[2], v[3], v[4], v[5], v[6]
	det := sxx*szz - sxz*sxz
	q := xm*xm*szz - 2*xm*zm*sxz + zm*zm*sxx
	ds := []float64{0, 0, szz, -2 * sxz, sxx, 0, 0}
	dq := []float64{2 * (xm*szz - zm*sxz), 2 * (zm*sxx - xm*sxz), zm * zm, -2 * xm * zm, xm * xm, 0, 0}
	b := 0.5 * q / det
	// F = ln A - B / k^2 - 2 ln k - ln T = 0 with A = r^2 / (2 sqrt(det)); dk = -F_p / F_k.
	grad = func(kk float64) []float64 {
		fk := 2*b/(kk*kk*kk) - 2/kk
		g := make([]float64, 7)
		for i := range g {
			fp := -ds[i]/(2*det) - 0.5*(dq[i]-q/det*ds[i])/(det*kk*kk)
			if i == 5 {
				fp += 2 / r
			}
			if i == 6 {
				fp -= 1 / th
			}
			g[i] = -fp / fk
		}
		return g
	}
	gl = make([]float64, 7)
	for i := range gl {
		gl[i] = ds[i]/(2*det) - dq[i]/q
	}
	gl[5] += 2 / r
	gl[6] -= 1 / th
	return grad, gl
}

func dilutionWarning(v, u, gl []float64, lower [][]float64, pc float64) *Warning {
	names := []string{"xm", "zm", "sxx", "sxz", "szz", "r", "threshold"}
	for _, i := range []int{5, 6} {
		if u[i] > 0 && v[i]-2*u[i] <= 0 {
			return &Warning{Kind: NearLimit, Input: names[i]}
		}
	}
	anyU := false
	for _, x := range u {
		anyU = anyU || x > 0
	}
	if !anyU {
		return nil
	}
	sd, devErr := Deviation(gl, u, lower)
	if devErr != nil {
		sd = 0 // an unusable deviation counts as 0, as before
	}
	if math.Log(pc/v[6]) <= 2*sd {
		return &Warning{Kind: NearLimit, Input: "threshold"}
	}
	return nil
}

func dilutionUncertain[V Float](values, devs []V, corr [][]V, exactOK bool) (PairUncertain[V], error) {
	if err := propagateShape(values, devs, 7); err != nil {
		return PairUncertain[V]{}, err
	}
	enc := alfanoEncounter(values)
	scales, err := PcDilutionScales(enc, values[5], values[6])
	if err != nil {
		return PairUncertain[V]{}, err
	}
	u, err := StdDevs(devs, []string{"xm", "zm", "sxx", "sxz", "szz", "r", "threshold"})
	if err != nil {
		return PairUncertain[V]{}, err
	}
	lower, err := Factor(corr, 7)
	if err != nil {
		return PairUncertain[V]{}, err
	}
	m, err := PcMaxSmallRadius(enc, values[5])
	if err != nil {
		return PairUncertain[V]{}, err
	}
	anyU := false
	for _, x := range u {
		anyU = anyU || x > 0
	}
	v := alfanoValues(values)
	grad, gl := dilutionSlopes(v)
	warning := dilutionWarning(v, u, gl, lower, float64(m.Pc))
	f := func(value V) Uncertain[V] {
		if exactOK && !anyU {
			return exactResult(value, 7)
		}
		out, err := finish(value, grad(float64(value)), u, lower, warning)
		if err != nil {
			return Unusable[V](noSlope)
		}
		return out
	}
	return PairUncertain[V]{Lo: f(scales[0]), Hi: f(scales[1])}, nil
}

func measuredSplit[V Float](a ...Measured[V]) (values, devs []V) {
	values, devs = make([]V, len(a)), make([]V, len(a))
	for i, m := range a {
		values[i], devs[i] = m.Value, m.StdDev
	}
	return values, devs
}

// PcMaxSmallRadiusU returns PcMaxSmallRadius with the first-order uncertainty of Pc and k.
func PcMaxSmallRadiusU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (PcMaxUncertain[V], error) {
	v, d := measuredSplit(xm, zm, sxx, sxz, szz, r)
	return maxSmallRadiusUncertain(v, d, nil, true)
}

// PcMaxSmallRadiusPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcMaxSmallRadiusPropagate[V Float](values, stdDevs []V, corr [][]V) (PcMaxUncertain[V], error) {
	return maxSmallRadiusUncertain(values, stdDevs, corr, false)
}

// PcOrientationBoundsU returns PcOrientationBounds with the first-order uncertainty of each bound.
func PcOrientationBoundsU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (PairUncertain[V], error) {
	v, d := measuredSplit(xm, zm, sxx, sxz, szz, r)
	return boundsUncertain(v, d, nil, true)
}

// PcOrientationBoundsPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcOrientationBoundsPropagate[V Float](values, stdDevs []V, corr [][]V) (PairUncertain[V], error) {
	return boundsUncertain(values, stdDevs, corr, false)
}

// PcMaxMajorAxisU returns PcMaxMajorAxis with the first-order uncertainty of Pc and k.
func PcMaxMajorAxisU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (PcMaxUncertain[V], error) {
	v, d := measuredSplit(xm, zm, sxx, sxz, szz, r)
	return majorUncertain(v, d, nil, true, false)
}

// PcMaxMajorAxisPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcMaxMajorAxisPropagate[V Float](values, stdDevs []V, corr [][]V) (PcMaxUncertain[V], error) {
	return majorUncertain(values, stdDevs, corr, false, false)
}

// PcMaxOrientationScaleU returns PcMaxOrientationScale with the first-order uncertainty of Pc and k.
func PcMaxOrientationScaleU[V Float](xm, zm, sxx, sxz, szz, r Measured[V]) (PcMaxUncertain[V], error) {
	v, d := measuredSplit(xm, zm, sxx, sxz, szz, r)
	return majorUncertain(v, d, nil, true, true)
}

// PcMaxOrientationScalePropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcMaxOrientationScalePropagate[V Float](values, stdDevs []V, corr [][]V) (PcMaxUncertain[V], error) {
	return majorUncertain(values, stdDevs, corr, false, true)
}

// PcSmallRadiusScaledU returns PcSmallRadiusScaled with its first-order uncertainty.
func PcSmallRadiusScaledU[V Float](xm, zm, sxx, sxz, szz, r, k Measured[V]) (Uncertain[V], error) {
	v, d := measuredSplit(xm, zm, sxx, sxz, szz, r, k)
	return scaledUncertain(v, d, nil)
}

// PcSmallRadiusScaledPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcSmallRadiusScaledPropagate[V Float](values, stdDevs []V, corr [][]V) (Uncertain[V], error) {
	return scaledUncertain(values, stdDevs, corr)
}

// PcDilutionScalesU returns PcDilutionScales with the first-order uncertainty of each scale.
func PcDilutionScalesU[V Float](xm, zm, sxx, sxz, szz, r, threshold Measured[V]) (PairUncertain[V], error) {
	v, d := measuredSplit(xm, zm, sxx, sxz, szz, r, threshold)
	return dilutionUncertain(v, d, nil, true)
}

// PcDilutionScalesPropagate takes values and std_devs in plain-call order and an optional correlation matrix.
func PcDilutionScalesPropagate[V Float](values, stdDevs []V, corr [][]V) (PairUncertain[V], error) {
	return dilutionUncertain(values, stdDevs, corr, false)
}
