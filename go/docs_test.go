package conjunction

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	document := string(must[[]byte](t)(os.ReadFile("../docs/go.md")))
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
	document := string(must[[]byte](t)(os.ReadFile("../docs/go.md")))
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
	if count != 30 {
		t.Fatalf("function map has %d entries, want 30", count)
	}
}
