//go:build cgo && ricemath_capi

package astroobscgo

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"

	"ricemath.com/astro-obs/internal/fixture"
)

// repoRoot returns the folder that holds the module folder, or "" when the module is not in a clone.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, statErr := os.Stat(filepath.Join(dir, "go.mod")); statErr == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			return ""
		}
		dir = parent
	}
}

// repoMissing fails or skips the test when a repository path does not exist.
func repoMissing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: not found in the repository", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads a file by its path from the repository root (the parent folder of the module folder).
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	root := repoRoot(t)
	if root == "" {
		repoMissing(t, rel)
	}
	data, err := os.ReadFile(filepath.Join(root, filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel)
	}
	return data
}

// repoDir opens a folder by its path from the repository root.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	root := repoRoot(t)
	if root != "" {
		path := filepath.Join(root, filepath.FromSlash(rel))
		if info, err := os.Stat(path); err == nil && info.IsDir() {
			return os.DirFS(path)
		}
	}
	repoMissing(t, rel)
	return nil
}

// repoTable reads a fixture table by its path from the repository root.
func repoTable(t *testing.T, rel string) *fixture.Table {
	t.Helper()
	table, err := fixture.Parse(repoFile(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return table
}
