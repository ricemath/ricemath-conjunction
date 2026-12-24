package conjunction_test

import (
	"errors"
	"fmt"

	conjunction "ricemath.com/conjunction"
)

func ExampleNormalCentredU() {
	// docs:uncertain:start
	plain, err := conjunction.NormalCentred(0.5, 2.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	centre := conjunction.Measured[float64]{Value: 0.5, StdDev: 0.1}
	half := conjunction.Exact(2.0)
	u, err := conjunction.NormalCentredU(centre, half)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("plain: %.10g\n", plain)
	fmt.Printf("value: %.10g\n", u.Value)
	fmt.Printf("std_dev: %.10g\n", u.StdDev)
	fmt.Printf("warning: %v\n", u.Warning)
	bad := conjunction.Unusable[float64]("no linear uncertainty")
	fmt.Printf("unavailable: %t\n", errors.Is(bad.Err, conjunction.ErrUnavailable))
	// docs:uncertain:end

	// Output:
	// plain: 0.9269831334
	// value: 0.9269831334
	// std_dev: 0.01119892952
	// warning: near_limit: half
	// unavailable: true
}
