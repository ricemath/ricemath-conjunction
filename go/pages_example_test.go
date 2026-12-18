package conjunction

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// goTool returns the go command that built this test.
func goTool() string {
	if path, err := exec.LookPath("go"); err == nil {
		return path
	}
	return "go"
}

// runDocProgram runs one main package in a temporary folder of the module and returns its output.
func runDocProgram(t *testing.T, source string) string {
	t.Helper()
	dir, err := os.MkdirTemp(".", "docexample")
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Errorf("remove temp dir %s: %v", dir, rmErr)
		}
	}()
	if err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command(goTool(), "run", "./"+dir).CombinedOutput() // #nosec: fixed command, test only
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return strings.TrimRight(string(out), "\n")
}

// TestReadmeExamplesRun runs each go block of README.md and compares its output with the text block after it.
// A block with `package main` runs alone. The other blocks are function bodies: they run in one program.
func TestReadmeExamplesRun(t *testing.T) {
	readme := goFile(t, "README.md")
	pairs := regexp.MustCompile("```go\n([^`]*)```\n\n```text\n([^`]*)```").FindAllStringSubmatch(readme, -1)
	if len(pairs) < 32 {
		t.Fatalf("README.md has %d example pairs, want at least 32", len(pairs))
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tconjunction \"ricemath.com/conjunction\"\n)\n\n")
	var wants []string
	for _, pair := range pairs {
		code, want := pair[1], strings.TrimRight(pair[2], "\n")
		if strings.HasPrefix(code, "package main") {
			if got := runDocProgram(t, code); got != want {
				t.Errorf("README.md program output:\n%s\nwant:\n%s", got, want)
			}
			continue
		}
		fmt.Fprintf(&program, "func ex%d() {\n", len(wants))
		for _, line := range strings.Split(strings.TrimRight(code, "\n"), "\n") {
			program.WriteString("\t" + line + "\n")
		}
		program.WriteString("}\n\n")
		wants = append(wants, want)
	}
	program.WriteString("func main() {\n")
	for i := range wants {
		fmt.Fprintf(&program, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	program.WriteString("}\n")
	blocks := strings.Split(runDocProgram(t, program.String()), "=== ")[1:]
	if len(blocks) != len(wants) {
		t.Fatalf("ran %d examples, want %d", len(blocks), len(wants))
	}
	for i, block := range blocks {
		_, got, _ := strings.Cut(block, "\n")
		if got = strings.TrimRight(got, "\n"); got != wants[i] {
			t.Errorf("README.md example %d output:\n%s\nwant:\n%s", i+1, got, wants[i])
		}
	}
}

// TestReadmeEveryFunctionHasASection checks that each exported function has a section with all parts.
func TestReadmeEveryFunctionHasASection(t *testing.T) {
	readme := goFile(t, "README.md")
	funcs := regexp.MustCompile(`(?m)^func ([A-Z]\w*)\[T Float\]`)
	count := 0
	files, globErr := filepath.Glob("*.go")
	if globErr != nil {
		t.Fatal(globErr)
	}
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		for _, m := range funcs.FindAllStringSubmatch(goFile(t, file), -1) {
			count++
			_, section, ok := strings.Cut(readme, "### `"+m[1]+"`\n")
			if !ok {
				t.Errorf("README.md: no section for %s", m[1])
				continue
			}
			section, _, _ = strings.Cut(section, "\n### ")
			for _, part := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
				if !strings.Contains(section, part) {
					t.Errorf("README.md: section %s has no %s", m[1], part)
				}
			}
		}
	}
	if count != 30 {
		t.Errorf("found %d generic functions, want 30", count)
	}
}
