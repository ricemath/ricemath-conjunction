package conjunction_test

import (
	"errors"
	"fmt"

	conjunction "github.com/ricemath/ricemath-conjunction-rust/go"
)

func ExamplePrincipal2d() {
	// docs:start
	p, err := conjunction.Principal2d(1.0, 0.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("principal_2d: %.10g %.10g %.10g\n", p.VarMajor, p.VarMinor, p.Angle)
	// docs:end

	// Output:
	// principal_2d: 1 1 0
}

func ExamplePcMaxSmallRadius() {
	e := conjunction.Encounter[float64]{Xm: 0.5, Zm: 0.0, Sxx: 1.0, Sxz: 0.0, Szz: 1.0}
	p, err := conjunction.PcMaxSmallRadius(e, 0.3)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("pc_max_small_radius: %.10g %.10g\n", p.Pc, p.K)
	// Output:
	// pc_max_small_radius: 0.1324365988 0.3535533906
}

func ExampleNormalInterval() {
	p, err := conjunction.NormalInterval(-1.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("normal_interval: %.10g\n", p)
	// Output:
	// normal_interval: 0.6826894921
}

func ExampleApsisGap() {
	gap, err := conjunction.ApsisGap(7000.0, 0.001, 7100.0, 0.01)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("apsis_gap: %.10g\n", gap)
	// Output:
	// apsis_gap: 22
}

func Example_errors() {
	// docs:start
	s1 := conjunction.State[float64]{R: [3]float64{100.0, 200.0, 300.0}, V: [3]float64{1.0, 2.0, 3.0}}
	s2 := conjunction.State[float64]{R: [3]float64{101.0, 199.0, 300.5}, V: [3]float64{1.0, 2.0, 3.0}}
	_, err := conjunction.ClosestApproach(s1, s2)
	fmt.Printf("no value: %t\n", errors.Is(err, conjunction.ErrNoValue))
	var detail *conjunction.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
	}
	// docs:end

	// Output:
	// no value: true
	// reason: the relative velocity is zero
}
