package conjunction

import (
	"errors"
	"math"
	"testing"
)

func TestPcEqualAreaSquareNaNRadius(t *testing.T) {
	_, err := PcEqualAreaSquare(Encounter[float64]{0, 0, 1, 0, 1}, math.NaN())
	var input *InvalidInputError
	failScreenIf(t, !errors.As(err, &input) || input.Name != "r", "radius %v", err)
}
