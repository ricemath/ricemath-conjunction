package conjunction

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-conjunction-rust/go/internal/fixture"
)

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64 // Largest route O error in units of eps * scale (bound k).
}

type replayTB interface {
	Helper()
	Errorf(string, ...any)
}

// replay checks all rows through f(option, field, args), splitting variant at
// its last slash. Inputs are rounded to T; oracle values stay in float64.
// Route O: |y-o| <= k*eps*scale; scale zero requires exact o.
// Route X: |y-x| <= k*eps*scale + |x-o|. Errors match kind and input name.
// Every failed check is collected into one Errorf starting with "failed rows".
func replay[T Float](t replayTB, function string, f func(string, string, []T) (T, error)) replayReport {
	t.Helper()
	report, failures := replayRows(function, f)
	if failures != "" {
		t.Errorf("failed rows: %s", failures)
	}
	return report
}

func replayRows[T Float](function string, f func(string, string, []T) (T, error)) (replayReport, string) {
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	report := replayReport{}
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		return report, err.Error()
	}
	for _, col := range strings.Fields("function variant args error o scale k x") {
		if table.Col(col) < 0 {
			return report, "missing column " + col
		}
	}
	var failures []string
	for _, row := range table.Rows {
		cell := func(col string) string { return row[table.Col(col)] }
		if cell("function") != function {
			continue
		}
		report.Rows++
		values, err := fixture.Floats(cell("args"), " ")
		if err != nil {
			failures = append(failures, err.Error())
			continue
		}
		args := make([]T, len(values))
		for i, v := range values {
			args[i] = T(v)
		}
		variant := cell("variant")
		option, field := "", variant
		if i := strings.LastIndex(variant, "/"); i >= 0 {
			option, field = variant[:i], variant[i+1:]
		}
		got, gotErr := f(option, field, args)
		at := fmt.Sprintf("%s %s variant=%s args=%v", name, function, variant, args)
		failures = append(failures, checkReplayRow(cell, float64(got), gotErr, at, float64(epsilon[T]()), &report)...)
	}
	if report.Rows == 0 {
		failures = append(failures, name+": no rows of "+function)
	}
	if report.ErrorRows+report.XRows > 2*report.Rows || math.IsNaN(report.Worst) {
		failures = append(failures, "inconsistent counts")
	}
	return report, strings.Join(failures, "\n")
}

func checkReplayRow(cell func(string) string, y float64, gotErr error, at string, eps float64, report *replayReport) []string {
	want := cell("error")
	if want != "-" {
		report.ErrorRows++
		var input *InvalidInputError
		ok := errors.Is(gotErr, ErrNoValue)
		if name, found := strings.CutPrefix(want, "InvalidInput:"); found {
			ok = errors.As(gotErr, &input) && input.Name == name
		}
		if !ok {
			return []string{fmt.Sprintf("%s: expected %s, got %v (%g)", at, want, gotErr, y)}
		}
		return nil
	}
	var numbers [4]float64
	for i, col := range []string{"o", "scale", "k", "x"} {
		v, present, err := fixture.Float(cell(col))
		if err != nil || (!present && col != "x") {
			return []string{at + ": bad number " + cell(col)}
		}
		numbers[i] = v
	}
	o, scale, k, x := numbers[0], numbers[1], numbers[2], numbers[3]
	if gotErr != nil {
		return []string{fmt.Sprintf("%s: expected %g, got %v", at, o, gotErr)}
	}
	unit := eps * scale
	bound, delta := k*unit, math.Abs(y-o)
	if unit > 0 {
		report.Worst = math.Max(report.Worst, delta/unit)
	}
	var failures []string
	if math.IsNaN(delta) || delta > bound {
		failures = append(failures, fmt.Sprintf("%s: route O: got %g, oracle %g, error %g, bound %g", at, y, o, delta, bound))
	}
	if cell("x") != "-" {
		report.XRows++
		dx := math.Abs(y - x)
		if math.IsNaN(dx) || dx > bound+math.Abs(x-o) {
			failures = append(failures, fmt.Sprintf("%s: route X: got %g, x %g", at, y, x))
		}
	}
	return failures
}

func replayPrincipal[T Float](t replayTB, f func(T, T, T) (Principal2[T], error)) replayReport {
	return replay(t, "principal_2d", func(_, field string, a []T) (T, error) {
		if len(a) != 3 {
			return 0, &NoValueError{Reason: "3 arguments"}
		}
		p, err := f(a[0], a[1], a[2])
		if err != nil {
			return 0, err
		}
		switch field {
		case "var_major":
			return p.VarMajor, nil
		case "var_minor":
			return p.VarMinor, nil
		case "angle":
			return p.Angle, nil
		default:
			return 0, &NoValueError{Reason: "field"}
		}
	})
}

func replayEncounter[T Float](t replayTB, function string, f func(Encounter[T]) (T, error)) replayReport {
	return replay(t, function, func(_, _ string, a []T) (T, error) {
		if len(a) != 5 {
			return 0, &NoValueError{Reason: "5 arguments"}
		}
		return f(Encounter[T]{a[0], a[1], a[2], a[3], a[4]})
	})
}

func replayRadius[T Float](t replayTB, function string, f func(Encounter[T], T) (T, error)) replayReport {
	return replay(t, function, func(_, _ string, a []T) (T, error) {
		if len(a) != 6 {
			return 0, &NoValueError{Reason: "6 arguments"}
		}
		return f(Encounter[T]{a[0], a[1], a[2], a[3], a[4]}, a[5])
	})
}
