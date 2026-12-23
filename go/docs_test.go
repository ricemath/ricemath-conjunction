package conjunction

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func goFile(t *testing.T, name string) string {
	t.Helper()
	return string(must[[]byte](t)(os.ReadFile(filepath.Clean(name))))
}

func TestPackageReadmeSections(t *testing.T) {
	readme := goFile(t, "README.md")
	last := -1
	for _, heading := range []string{"# conjunction, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n"} {
		at := strings.Index(readme, heading)
		if at < 0 || at <= last {
			t.Errorf("README.md: heading %q missing or out of order", strings.TrimSpace(heading))
		}
		last = at
	}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/conjunction.svg)](https://pkg.go.dev/ricemath.com/conjunction)") {
		t.Error("README.md: missing badge")
	}
}

// firstExample returns the first docs:start code and the Output lines of its example.
func firstExample(t *testing.T) (code string, output []string) {
	t.Helper()
	source := goFile(t, "example_test.go")
	_, rest, ok := strings.Cut(source, "// docs:start\n")
	if !ok {
		t.Fatal("example_test.go: no docs:start")
	}
	code, rest, ok = strings.Cut(rest, "\t// docs:end")
	if !ok {
		t.Fatal("example_test.go: no docs:end")
	}
	code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
	_, rest, ok = strings.Cut(rest, "// Output:\n")
	if !ok {
		t.Fatal("example_test.go: no Output")
	}
	var lines []string
	for _, line := range strings.Split(rest, "\n") {
		text, comment := strings.CutPrefix(strings.TrimSpace(line), "// ")
		if !comment {
			break
		}
		lines = append(lines, text)
	}
	return code, lines
}

func TestPackageReadmeExample(t *testing.T) {
	readme := goFile(t, "README.md")
	code, want := firstExample(t)
	_, rest, ok := strings.Cut(readme, "```go\npackage main")
	block, _, end := strings.Cut("package main"+rest, "```\n")
	if !ok || !end {
		t.Fatal("README.md: missing go block")
	}
	kept := make([]string, 0, 16)
	skip := false
	for _, line := range strings.Split(block, "\n") {
		switch {
		case line == "package main", line == "func main() {", line == "}":
			continue
		case line == "import (":
			skip = true
			continue
		case skip:
			skip = line != ")"
			continue
		}
		kept = append(kept, strings.TrimPrefix(line, "\t"))
	}
	if got := strings.TrimLeft(strings.Join(kept, "\n"), "\n"); got != code {
		t.Errorf("README.md go block differs from the first docs example:\n%s\nwant:\n%s", got, code)
	}
	_, rest, ok = strings.Cut(readme, "```text\n")
	output, _, end := strings.Cut(rest, "\n```")
	if !ok || !end {
		t.Fatal("README.md: missing text block")
	}
	lines := strings.Split(output, "\n")
	if len(lines) != len(want) {
		t.Fatalf("README.md output has %d lines, want %d", len(lines), len(want))
	}
	for i := range want {
		if lines[i] != want[i] {
			t.Errorf("README.md output line %d: got %q, want %q", i+1, lines[i], want[i])
		}
	}
}

func TestPackageLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(goFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	changelog := goFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if len(m) < 2 || m[1] != Version {
		t.Errorf("CHANGELOG.md top version %v, want %s", m, Version)
	}
	if !strings.Contains(changelog, "go/v<version>") {
		t.Error("CHANGELOG.md: missing tag form go/v<version>")
	}
}

func TestNoReplaceLine(t *testing.T) {
	for _, e := range must[[]os.DirEntry](t)(os.ReadDir(".")) {
		if e.IsDir() || e.Name() == "docs_test.go" {
			continue
		}
		text := goFile(t, e.Name())
		for _, line := range strings.Split(text, "\n") {
			if strings.Contains(line, "replace") && strings.Contains(line, "ricemath.com/conjunction") {
				t.Errorf("%s: replace line for the module: %q", e.Name(), line)
			}
		}
		if strings.Contains(text, "github.com/ricemath/ricemath-conjunction-rust/go") {
			t.Errorf("%s: old module path", e.Name())
		}
	}
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	source := string(must[[]byte](t)(os.ReadFile("example_test.go")))
	files := token.NewFileSet()
	file := must[*ast.File](t)(parser.ParseFile(files, "example_test.go", source, parser.ParseComments))
	var outputs []string
	marked := 0
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || function.Body == nil {
			continue
		}
		body := source[files.Position(function.Body.Pos()).Offset:files.Position(function.Body.End()).Offset]
		_, rest, start := strings.Cut(body, "// docs:start\n")
		if !start {
			continue
		}
		marked++
		code, _, end := strings.Cut(rest, "\t// docs:end")
		if !end {
			t.Fatalf("%s: missing docs:end", function.Name.Name)
		}
		code = strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t")
		if !strings.Contains(document, "```go\n"+code+"```\n") {
			t.Errorf("%s: marked code missing from a go block in docs/go.md", function.Name.Name)
		}
		_, output, ok := strings.Cut(body, "// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output", function.Name.Name)
		}
		for _, line := range strings.Split(output, "\n") {
			line = strings.TrimSpace(line)
			if text, comment := strings.CutPrefix(line, "// "); comment {
				outputs = append(outputs, text)
			}
		}
	}
	if marked != 2 {
		t.Fatalf("marked examples: got %d, want 2", marked)
	}
	checkDocsOutput(t, document, outputs)
}

func checkDocsOutput(t *testing.T, document string, outputs []string) {
	t.Helper()
	_, rest, ok := strings.Cut(document, "<!-- expected output of go/example_test.go -->\n")
	if !ok {
		t.Fatal("docs/go.md: missing expected output marker")
	}
	_, rest, ok = strings.Cut(rest, "```text\n")
	output, _, end := strings.Cut(rest, "\n```")
	if !ok || !end {
		t.Fatal("docs/go.md: missing expected output text block")
	}
	lines := strings.Split(output, "\n")
	if len(lines) != len(outputs) {
		t.Fatalf("docs/go.md: output has %d lines, want %d", len(lines), len(outputs))
	}
	for i, want := range outputs {
		if lines[i] != want {
			t.Errorf("docs/go.md output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	document := string(repoFile(t, "docs/go.md"))
	source := must[[]byte](t)(os.ReadFile("encounter_test.go"))
	file := must[*ast.File](t)(parser.ParseFile(token.NewFileSet(), "encounter_test.go", source, 0))
	count := 0
	for _, declaration := range file.Decls {
		function, ok := declaration.(*ast.FuncDecl)
		if !ok || function.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(function.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			instance, ok := entry.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := instance.X.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(document, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing function %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 31 {
		t.Fatalf("function map has %d entries, want 31", count)
	}
}
