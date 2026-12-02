package conjunction

import (
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

func geometryState[T Float](a []T) State[T] {
	return State[T]{[3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}}
}
func geometryCov[T Float](a []T) Cov3[T] { return Cov3[T]{a[0], a[1], a[2], a[3], a[4], a[5]} }

func geometryEvaluate[T Float](name, field string, a []T) (T, error) {
	s := geometryState(a)
	var value any
	var err error
	switch name {
	case "rtn_frame":
		value, err = RtnFrame(s)
	case "cov_rtn_to_inertial":
		value, err = CovRtnToInertial(s, geometryCov(a[6:]))
	case "cov_inertial_to_rtn":
		value, err = CovInertialToRtn(s, geometryCov(a[6:]))
	case "closest_approach":
		value, err = ClosestApproach(s, geometryState(a[6:]))
	case "encounter_frame":
		value, err = EncounterFrame(s, geometryState(a[6:]))
	case "relative_state_rtn":
		value, err = RelativeStateRtn(s, geometryState(a[6:]))
	case "miss_vector_rtn":
		value, err = MissVectorRtn(s, geometryState(a[6:]))
	case "encounter_plane":
		value, err = EncounterPlane(s, geometryState(a[6:]), geometryCov(a[12:]), geometryCov(a[18:]))
	case "encounter_plane_rtn":
		value, err = EncounterPlaneRtn(s, geometryState(a[6:]), geometryCov(a[12:]), geometryCov(a[18:]))
	default:
		return 0, &NoValueError{Reason: "unknown fixture function"}
	}
	if err != nil {
		return 0, err
	}
	v := reflect.ValueOf(value)
	axis, component, array := strings.Cut(field, "_")
	if v.Kind() == reflect.Struct {
		v = v.FieldByName(strings.ToUpper(axis[:1]) + axis[1:])
	}
	if array {
		v = v.Index(strings.Index("xyz", component))
	} else if v.Kind() == reflect.Array {
		v = v.Index(strings.Index("xyz", field))
	}
	return T(v.Float()), nil
}

func geometryReplay[T Float](t *testing.T) {
	t.Helper()
	suffix := ".tsv"
	if is32[T]() {
		suffix = "_f32.tsv"
	}
	for _, path := range []string{"fixtures/values", "data/rtn", "data/encounter_rtn"} {
		table := must[*fixture.Table](t)(fixture.Read("../tests/" + path + suffix))
		report := replayReport{}
		for _, row := range table.Rows {
			cell := func(key string) string { return row[table.Col(key)] }
			if path == "fixtures/values" && !map[string]bool{"closest_approach": true, "encounter_frame": true, "encounter_plane": true}[cell("function")] {
				continue
			}
			numbers := must[[]float64](t)(fixture.Floats(cell("args"), " "))
			a := make([]T, len(numbers))
			for i, v := range numbers {
				a[i] = T(v)
			}
			y, err := geometryEvaluate(cell("function"), cell("variant"), a)
			report.Rows++
			for _, failure := range checkReplayRow(cell, float64(y), err, strings.Join(row, "\t"), float64(epsilon[T]()), &report) {
				t.Error(failure)
			}
		}
		want := map[string]int{"fixtures/values": 356, "data/rtn": 536, "data/encounter_rtn": 698}[path]
		if is32[T]() {
			want = map[string]int{"fixtures/values": 351, "data/rtn": 508, "data/encounter_rtn": 698}[path]
		}
		check(t, report.Rows == want, path, report.Rows, want)
		t.Logf("%s%s: %+v", path, suffix, report)
	}
}

func TestClosestApproachReplayF64(t *testing.T) { geometryReplay[float64](t) }
func TestClosestApproachReplayF32(t *testing.T) { geometryReplay[float32](t) }
