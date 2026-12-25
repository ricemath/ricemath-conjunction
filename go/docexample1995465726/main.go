package main

import (
	"errors"
	"fmt"

	conjunction "ricemath.com/conjunction"
)

func main() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	_, err := conjunction.PcFoster(e, 0.0)
	var bad *conjunction.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("input %s: %s\n", bad.Name, bad.Reason)
	}
	fmt.Println(errors.Is(err, conjunction.ErrInvalidInput))
	fmt.Println(errors.Is(err, conjunction.ErrNoValue))
}
