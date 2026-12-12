package astroobs

import (
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readGoDocFile(t *testing.T, path string) string {
	t.Helper()
	if local, ok := strings.CutPrefix(path, "go/"); ok {
		data, err := fs.ReadFile(os.DirFS("."), local)
		if err != nil {
			t.Fatal(err)
		}
		return string(data)
	}
	return string(repoFile(t, path))
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	// Given the marked examples, when the document is read, then code and output agree.
	document := readGoDocFile(t, "docs/go.md")
	source := readGoDocFile(t, "go/example_test.go")
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var outputs strings.Builder
	marked := 0
	for _, example := range doc.Examples(file) {
		start := positions.Position(example.Code.Pos()).Offset
		end := positions.Position(example.Code.End()).Offset
		_, body, found := strings.Cut(source[start:end], "// docs:start\n")
		if !found {
			continue
		}
		body, _, found = strings.Cut(body, "// docs:end")
		if !found {
			t.Fatalf("Example%s: missing docs:end", example.Name)
		}
		var code strings.Builder
		for _, line := range strings.Split(strings.TrimRight(body, "\n\t "), "\n") {
			code.WriteString(strings.TrimPrefix(line, "\t") + "\n")
		}
		if !strings.Contains(document, "```go\n"+code.String()+"```") {
			t.Errorf("Example%s: marked code is absent from a go block", example.Name)
		}
		outputs.WriteString(example.Output)
		marked++
	}
	if marked != 2 {
		t.Fatalf("marked examples: got %d, want 2", marked)
	}
	marker := "<!-- expected output of go/example_test.go -->\n```text\n"
	_, output, found := strings.Cut(document, marker)
	if !found {
		t.Fatal("document lacks the expected output marker and text block")
	}
	assertDocOutput(t, document, marker, output, outputs.String())
}

func assertDocOutput(t *testing.T, document, marker, output, expected string) {
	t.Helper()
	output, _, found := strings.Cut(output, "```")
	if !found {
		t.Fatal("expected output block has no closing fence")
	}
	if output == expected {
		return
	}
	line := strings.Count(document[:strings.Index(document, marker)+len(marker)], "\n") + 1
	for output != expected {
		got, restGot, moreGot := strings.Cut(output, "\n")
		want, restWant, moreWant := strings.Cut(expected, "\n")
		if got != want || moreGot != moreWant {
			t.Fatalf("docs/go.md:%d: output line: got %q, want %q", line, got, want)
		}
		output, expected = restGot, restWant
		line++
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	// Given the Rust-to-Go inventory, when the document is read, then each port is named.
	document := readGoDocFile(t, "docs/go.md")
	_, inventory, found := strings.Cut(readGoDocFile(t, "go/snr_test.go"), "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	if !found {
		t.Fatal("Rust-to-Go inventory function is absent")
	}
	inventory, _, _ = strings.Cut(inventory, "\n\t}")
	pattern := regexp.MustCompile(`"([a-z][a-z0-9_]*)":\s+([A-Z][A-Za-z0-9]*)\[float64\],`)
	entries := pattern.FindAllStringSubmatch(inventory, -1)
	for _, entry := range entries {
		for _, name := range entry[1:] {
			if !strings.Contains(document, "`"+name+"`") {
				t.Errorf("document does not name %s", name)
			}
		}
	}
	if len(entries) != 53 {
		t.Errorf("inventory: got %d functions, want 53", len(entries))
	}
}

func TestGoReadmeHasSectionsInOrder(t *testing.T) {
	// Given go/README.md, when its headings are read, then they are in the required order.
	readme := readGoDocFile(t, "go/README.md")
	want := []string{"# astroobs", "## Install", "## Example", "## Functions", "## Errors", "## Accuracy", "## Versions", "## Documentation", "## Licence"}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/astro-obs.svg)](https://pkg.go.dev/ricemath.com/astro-obs)") {
		t.Error("README.md lacks the Go Reference badge")
	}
	var got []string
	inFence := false
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "```") {
			inFence = !inFence
		}
		if !inFence && strings.HasPrefix(line, "#") {
			got = append(got, line)
		}
	}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("README.md headings: got %q, want %q", got, want)
	}
}

func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	source := readGoDocFile(t, "go/example_test.go")
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	for _, example := range doc.Examples(file) {
		start := positions.Position(example.Code.Pos()).Offset
		end := positions.Position(example.Code.End()).Offset
		_, body, found := strings.Cut(source[start:end], "// docs:start\n")
		if !found {
			continue
		}
		body, _, _ = strings.Cut(body, "// docs:end")
		var b strings.Builder
		for _, line := range strings.Split(strings.TrimRight(body, "\n\t "), "\n") {
			b.WriteString(strings.TrimPrefix(line, "\t") + "\n")
		}
		return b.String(), example.Output
	}
	t.Fatal("no marked example")
	return "", ""
}

func TestGoReadmeHoldsTheExample(t *testing.T) {
	// Given go/README.md, when its blocks are read, then they equal the first marked example and its output.
	readme := readGoDocFile(t, "go/README.md")
	code, output := firstMarkedExample(t)
	_, goBlock, found := strings.Cut(readme, "```go\n")
	if !found {
		t.Fatal("README.md has no go block")
	}
	goBlock, _, found = strings.Cut(goBlock, "```")
	if !found {
		t.Fatal("README.md go block has no closing fence")
	}
	_, body, found := strings.Cut(goBlock, "func main() {\n")
	if !found {
		t.Fatal("README.md go block has no func main")
	}
	body = strings.TrimSuffix(strings.TrimRight(body, "\n"), "\n}")
	var kept strings.Builder
	for _, line := range strings.Split(body, "\n") {
		kept.WriteString(strings.TrimPrefix(line, "\t") + "\n")
	}
	if kept.String() != code {
		t.Errorf("README.md go block differs from the example:\ngot:\n%s\nwant:\n%s", kept.String(), code)
	}
	marker := "```text\n"
	_, text, found := strings.Cut(readme, marker)
	if !found {
		t.Fatal("README.md has no text block")
	}
	assertDocOutput(t, readme, marker, text, output)
}

func TestGoDocLinksResolve(t *testing.T) {
	// Given the Markdown files of go/, when their links are read, then each is a file in go/ or an https link.
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(readGoDocFile(t, "go/"+name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q is not an https link or a file in go/", name, target)
			}
		}
	}
}

func TestGoChangelogTopVersionIsVersion(t *testing.T) {
	// Given go/CHANGELOG.md, when its first release heading is read, then it equals Version.
	changelog := readGoDocFile(t, "go/CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("CHANGELOG.md top version: got %v, want %q", top, Version)
	}
	if !strings.Contains(changelog, "`go/v"+Version+"`") {
		t.Error("CHANGELOG.md does not name the tag go/v" + Version)
	}
}

func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	// Given the files of go/, when they are read, then none has a replace line for the module.
	bad := regexp.MustCompile(`replace\s+ricemath\.com/astro-obs|github\.com/ricemath/ricemath-astro-obs-rust/go`)
	err := fs.WalkDir(os.DirFS("."), ".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() || strings.HasSuffix(path, "docs_test.go") {
			return err
		}
		data, readErr := fs.ReadFile(os.DirFS("."), path)
		if readErr == nil && bad.Match(data) {
			t.Errorf("%s names a replace line or the old repository path", path)
		}
		return readErr
	})
	if err != nil {
		t.Fatal(err)
	}
}
