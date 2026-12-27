package main

import (
	"fmt"

	conjunction "ricemath.com/conjunction"
)

func main() {
	p, err := conjunction.Principal2d(1.0, 0.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("principal_2d: %.10g %.10g %.10g\n", p.VarMajor, p.VarMinor, p.Angle)
}
