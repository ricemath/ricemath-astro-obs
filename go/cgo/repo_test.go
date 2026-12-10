//go:build cgo && ricemath_capi

package astroobscgo

import (
	"os"
	"path/filepath"
	"testing"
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
