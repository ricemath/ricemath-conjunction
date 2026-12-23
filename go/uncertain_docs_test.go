package conjunction

import (
	"os"
	"strings"
	"testing"
)

func TestDocsGoUncertaintySection(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	head, section, ok := strings.Cut(document, "## Uncertainty calls\n")
	if !ok {
		t.Fatal("docs/go.md: missing uncertainty section")
	}
	for _, word := range []string{"uncertain", "Measured", "std_dev", "near_limit"} {
		if strings.Contains(head, word) {
			t.Errorf("docs/go.md: %q appears before the uncertainty section", word)
		}
	}
	if !strings.Contains(head, "```go\np, err := conjunction.Principal2d") {
		t.Error("docs/go.md: plain example missing before the uncertainty section")
	}
	for _, want := range []string{
		"NormalCentred(centre, half)", "NormalCentredU", "plain call is unchanged",
		"standard deviation in the unit", "near_limit", "ErrUnavailable", "Exact(",
	} {
		if !strings.Contains(section, want) {
			t.Errorf("uncertainty section lacks %q", want)
		}
	}
	data, err := os.ReadFile("uncertain_docs_example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	source := string(data)
	code := strings.SplitN(strings.SplitN(source, "// docs:uncertain:start\n", 2)[1], "\t// docs:uncertain:end", 2)[0]
	code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
	if !strings.Contains(section, "```go\n"+code+"```\n") {
		t.Error("docs/go.md: uncertainty example differs from uncertain_docs_example_test.go")
	}
	_, out, _ := strings.Cut(source, "// Output:\n")
	var lines []string
	for _, l := range strings.Split(out, "\n") {
		if text, c := strings.CutPrefix(strings.TrimSpace(l), "// "); c {
			lines = append(lines, text)
		}
	}
	if !strings.Contains(section, "```text\n"+strings.Join(lines, "\n")+"\n```") {
		t.Error("docs/go.md: uncertainty output differs from the example")
	}
}
