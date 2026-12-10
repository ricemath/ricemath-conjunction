package conjunction

import (
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"ricemath.com/conjunction/internal/fixture"
)

// repoRoot returns the parent folder of the module folder, found from go.mod upward.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir := must[string](t)(os.Getwd())
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// missing fails the test in the repository (RICEMATH_REPO_TESTS=1) and skips it elsewhere.
func missing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: missing file or folder of the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		missing(t, rel)
	}
	return data
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if info, err := os.Stat(path); err != nil || !info.IsDir() {
		missing(t, rel)
	}
	return os.DirFS(path)
}

// replayTable reads a table of tests/: fixtures come from testdata, other tables from the repository.
func replayTable(t *testing.T, path string) *fixture.Table {
	t.Helper()
	if name, ok := strings.CutPrefix(path, "fixtures/"); ok {
		return must[*fixture.Table](t)(fixture.Read("testdata/fixtures/" + name))
	}
	return must[*fixture.Table](t)(fixture.Parse(repoFile(t, "tests/"+path)))
}
