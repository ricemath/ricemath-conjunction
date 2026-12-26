package main

import (
	"fmt"

	conjunction "ricemath.com/conjunction"
)

func ex0() {
	s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
	v, err := conjunction.ClosestApproach(s1, s2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", v.T, v.Miss, v.Speed)
}

func ex1() {
	s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
	v, err := conjunction.EncounterFrame(s1, s2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", v.X[0], v.X[1], v.X[2])
	fmt.Printf("%.10g %.10g %.10g\n", v.Y[0], v.Y[1], v.Y[2])
	fmt.Printf("%.10g %.10g %.10g\n", v.Z[0], v.Z[1], v.Z[2])
}

func ex2() {
	s := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	v, err := conjunction.RtnFrame(s)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", v.X[0], v.X[1], v.X[2])
	fmt.Printf("%.10g %.10g %.10g\n", v.Y[0], v.Y[1], v.Y[2])
	fmt.Printf("%.10g %.10g %.10g\n", v.Z[0], v.Z[1], v.Z[2])
}

func ex3() {
	s := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	c := conjunction.Cov3[float64]{Xx: 1, Xy: 0.1, Yy: 2, Zz: 3}
	v, err := conjunction.CovRtnToInertial(s, c)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g %.10g %.10g %.10g\n", v.Xx, v.Xy, v.Xz, v.Yy, v.Yz, v.Zz)
}

func ex4() {
	s := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	c := conjunction.Cov3[float64]{Xx: 1, Xy: 0.1, Yy: 2, Zz: 3}
	v, err := conjunction.CovInertialToRtn(s, c)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g %.10g %.10g %.10g\n", v.Xx, v.Xy, v.Xz, v.Yy, v.Yz, v.Zz)
}

func ex5() {
	s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
	c1_rtn := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
	c2_rtn := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
	v, err := conjunction.EncounterPlaneRtn(s1, s2, c1_rtn, c2_rtn)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Xm, v.Zm, v.Sxx, v.Sxz, v.Szz)
}

func ex6() {
	s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
	v, err := conjunction.RelativeStateRtn(s1, s2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", v.R[0], v.R[1], v.R[2])
	fmt.Printf("%.10g %.10g %.10g\n", v.V[0], v.V[1], v.V[2])
}

func ex7() {
	s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
	v, err := conjunction.MissVectorRtn(s1, s2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", v[0], v[1], v[2])
}

func ex8() {
	s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
	s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
	c1 := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
	c2 := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
	v, err := conjunction.EncounterPlane(s1, s2, c1, c2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Xm, v.Zm, v.Sxx, v.Sxz, v.Szz)
}

func ex9() {
	sxx := 4.0
	sxy := 1.0
	syy := 2.0
	v, err := conjunction.Principal2d(sxx, sxy, syy)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g %.10g\n", v.VarMajor, v.VarMinor, v.Angle)
}

func ex10() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	v, err := conjunction.Mahalanobis2d(e)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex11() {
	c := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
	d, err := conjunction.Mahalanobis3d([3]float64{0, 0, 0}, [3]float64{3, 4, 0}, c, c)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", d)
}

func ex12() {
	c := conjunction.Cov3[float64]{Xx: 4, Yy: 1, Zz: 1}
	d, err := conjunction.Mahalanobis3dCombined([3]float64{2, 0, 0}, c)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", d)
}

func ex13() {
	c := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
	out := make([]conjunction.Result3[float64], 1)
	err := conjunction.Mahalanobis3dBatch([][3]float64{{0, 0, 0}}, [][3]float64{{0, 0, 2}},
		[]conjunction.Cov3[float64]{c}, []conjunction.Cov3[float64]{c}, out)
	if err != nil || out[0].Err != nil {
		fmt.Println(err, out[0].Err)
		return
	}
	fmt.Printf("%.10g\n", out[0].Value)
}

func ex14() {
	p, err := conjunction.Mahalanobis3dTail(2.0)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", p)
}

func ex15() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcSmallRadius(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex16() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcFoster(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex17() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcChan(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex18() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcEqualAreaSquare(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex19() {
	mean := conjunction.State[float64]{V: [3]float64{0, 1, 0}}
	var covariance [6][6]float64
	draws := make([]float64, 12) // two draws of zeros, not a random experiment
	v, err := conjunction.PcMonteCarlo(mean, covariance, 1.0, draws, 0.05)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Println(v.Hits, v.Samples, v.Pc, v.Interval)
}

func ex20() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcMaxSmallRadius(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", v.Pc, v.K)
}

func ex21() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcOrientationBounds(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", v[0], v[1])
}

func ex22() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcMaxMajorAxis(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", v.Pc, v.K)
}

func ex23() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	v, err := conjunction.PcMaxOrientationScale(e, r)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", v.Pc, v.K)
}

func ex24() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	k := 1.5
	v, err := conjunction.PcSmallRadiusScaled(e, r, k)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex25() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	r := 0.1
	threshold := 0.001
	v, err := conjunction.PcDilutionScales(e, r, threshold)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", v[0], v[1])
}

func ex26() {
	lo := -1.0
	hi := 1.0
	v, err := conjunction.NormalInterval(lo, hi)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex27() {
	centre := 0.5
	half := 1.5
	v, err := conjunction.NormalCentred(centre, half)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex28() {
	x := 1.96
	v, err := conjunction.NormalUpperTail(x)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex29() {
	q := 0.025
	v, err := conjunction.NormalUpperQuantile(q)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex30() {
	p := 0.975
	v, err := conjunction.NormalQuantile(p)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex31() {
	a1 := 7000.0
	e1 := 0.001
	a2 := 7100.0
	e2 := 0.002
	v, err := conjunction.ApsisGap(a1, e1, a2, e2)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex32() {
	miss := 0.2
	speed := 14.9
	d := 1.0
	v, err := conjunction.EncounterDuration(miss, speed, d)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func ex33() {
	dr := [3]float64{-10, 0.5, 0}
	dv := [3]float64{10, 0, 0}
	axes := [3]float64{1, 1, 1}
	v, err := conjunction.EllipsoidEntryExit(dr, dv, axes)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g %.10g\n", v[0], v[1])
}

func ex34() {
	dr := [3]float64{-10, 0.5, 0}
	dv := [3]float64{10, 0, 0}
	axes := [3]float64{1, 1, 1}
	v, err := conjunction.EllipsoidDuration(dr, dv, axes)
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Printf("%.10g\n", v)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
}
