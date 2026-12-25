package conjunction

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// uncertainExempt names a C function with an uncertainty form that Go does not offer, with the reason.
var uncertainExempt = map[string]string{}

// goName turns a C base name into the Go name: pc_max_small_radius -> PcMaxSmallRadius.
func goName(c string) string {
	var b strings.Builder
	for _, part := range strings.Split(c, "_") {
		switch part {
		case "2d":
			b.WriteString("2d")
		case "":
		default:
			b.WriteString(strings.ToUpper(part[:1]) + part[1:])
		}
	}
	return b.String()
}

// uncertainGap returns the C functions with an uncertainty form that the Go sources lack.
func uncertainGap(header, goSource string) []string {
	pattern := regexp.MustCompile(`\brm_conjunction_([a-z0-9_]+?)(?:_f32)?_(?:u|propagate)(?:_f32)?\s*\(`)
	seen := map[string]bool{}
	var gaps []string
	for _, m := range pattern.FindAllStringSubmatch(header, -1) {
		name := m[1]
		if seen[name] || uncertainExempt[name] != "" {
			continue
		}
		seen[name] = true
		if !strings.Contains(goSource, "func "+goName(name)+"Propagate[") {
			gaps = append(gaps, name)
		}
	}
	return gaps
}

func goSources(t *testing.T) string {
	files, err := filepath.Glob("uncertain*.go")
	check(t, err == nil && len(files) > 0, err)
	var all strings.Builder
	for _, f := range files {
		if !strings.HasSuffix(f, "_test.go") {
			data, err := os.ReadFile(filepath.Clean(f))
			check(t, err == nil, err)
			all.Write(data)
		}
	}
	return all.String()
}

// Scenario: Coverage of the uncertainty forms of the C header.
func TestUncertainCoverageOfHeader(t *testing.T) {
	header := string(repoFile(t, "capi/include/ricemath_conjunction_uncertain.h"))
	source := goSources(t)
	if gaps := uncertainGap(header, source); len(gaps) > 0 {
		t.Errorf("no Go uncertainty form for: %s", strings.Join(gaps, ", "))
	}
	// A copy without one function must fail and name it.
	reduced := strings.Replace(source, "func MissVectorRtnPropagate[", "func Removed[", 1)
	gaps := uncertainGap(header, reduced)
	check(t, len(gaps) == 1 && gaps[0] == "miss_vector_rtn", gaps)
}
