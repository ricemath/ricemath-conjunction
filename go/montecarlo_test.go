package conjunction

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

func mcState[T Float]() State[T] { return State[T]{V: [3]T{0, 1, 0}} }

func mcCovariance[T Float]() (c [6][6]T) {
	for i := 0; i < 3; i++ {
		c[i][i] = 1
	}
	return c
}

func mcProperties[T Float](t *testing.T) {
	z := []T{0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0}
	first := must[MonteCarlo[T]](t)(PcMonteCarlo(mcState[T](), mcCovariance[T](), 1, z, 0.05))
	second := must[MonteCarlo[T]](t)(PcMonteCarlo(mcState[T](), mcCovariance[T](), 1, z, 0.05))
	check(t, first.Hits == 1 && first.Samples == 3, first)
	check(t, first == second, first, second)
	check(t, math.Abs(float64(first.Pc)-1.0/3) <= float64(epsilon[T]()), first.Pc)
	_, err := PcMonteCarlo(mcState[T](), mcCovariance[T](), 0, z, 0.5)
	requireInput(t, err, "r")
	_, err = PcMonteCarlo(mcState[T](), mcCovariance[T](), 1, z, 1)
	requireInput(t, err, "alpha")
	_, err = PcMonteCarlo(mcState[T](), mcCovariance[T](), 1, z[:5], 0.5)
	requireInput(t, err, "normals")
	bad := mcState[T]()
	bad.V[2] = T(math.NaN())
	_, err = PcMonteCarlo(bad, mcCovariance[T](), 1, z, 0.5)
	requireInput(t, err, "relative")
	c := mcCovariance[T]()
	c[0][1] = 1
	_, err = PcMonteCarlo(mcState[T](), c, 1, z, 0.5)
	requireInput(t, err, "covariance")
}

func TestPcMonteCarloPropertiesF64(t *testing.T) { mcProperties[float64](t) }
func TestPcMonteCarloPropertiesF32(t *testing.T) { mcProperties[float32](t) }

func mcReplay[T Float](t *testing.T) {
	checked := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/monte_carlo.tsv")), "\n") {
		cells := strings.Split(line, "\t")
		if len(cells) != 8 || cells[0] != "pc_monte_carlo" {
			continue
		}
		var a []T
		for _, s := range strings.Fields(cells[2]) {
			v, err := strconv.ParseFloat(s, 64)
			check(t, err == nil, s)
			a = append(a, T(v))
		}
		var covariance [6][6]T
		for i := range covariance {
			copy(covariance[i][:], a[6+6*i:12+6*i])
		}
		got := must[MonteCarlo[T]](t)(PcMonteCarlo(State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}, covariance, a[42], a[44:], a[43]))
		o, errO := strconv.ParseFloat(cells[4], 64)
		check(t, errO == nil, cells[4])
		x, errX := strconv.ParseFloat(cells[7], 64)
		check(t, errX == nil, cells[7])
		switch cells[1] {
		case "hits":
			check(t, float64(got.Hits) == math.Round(o), got.Hits, o)
		default:
			y := map[string]T{"pc": got.Pc, "low": got.Interval[0], "high": got.Interval[1]}[cells[1]]
			for _, ref := range []float64{o, x} {
				check(t, math.Abs(float64(y)-ref) <= 64*float64(epsilon[T]()), cells[1], y, ref)
			}
		}
		checked++
	}
	check(t, checked == 48, checked)
}

func TestPcMonteCarloReplayF64(t *testing.T) { mcReplay[float64](t) }
func TestPcMonteCarloReplayF32(t *testing.T) { mcReplay[float32](t) }
