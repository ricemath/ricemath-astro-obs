package astroobs

import (
	"fmt"
	"go/doc"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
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
	// Given go/README.md, when its headings are read, then the page parts are in the required order.
	readme := readGoDocFile(t, "go/README.md")
	want := []string{"# astroobs, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/astro-obs.svg)](https://pkg.go.dev/ricemath.com/astro-obs)") {
		t.Error("README.md lacks the Go Reference badge")
	}
	var got []string
	inFence := false
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "```") {
			inFence = !inFence
		}
		if !inFence && (strings.HasPrefix(line, "# ") || strings.HasPrefix(line, "## ")) {
			got = append(got, line)
		}
	}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("README.md headings: got %q, want %q", got, want)
	}
}

func TestGoReadmeHasASectionForEveryFunction(t *testing.T) {
	// Given go/README.md, when its function sections are read, then each public function has one with all seven parts.
	readme := readGoDocFile(t, "go/README.md")
	_, inventory, found := strings.Cut(readGoDocFile(t, "go/snr_test.go"), "func TestEveryRustFunctionHasAGoFunction(t *testing.T) {")
	if !found {
		t.Fatal("Rust-to-Go inventory function is absent")
	}
	inventory, _, _ = strings.Cut(inventory, "\n\t}")
	entries := regexp.MustCompile(`"([a-z][a-z0-9_]*)":\s+([A-Z][A-Za-z0-9]*)\[float64\],`).FindAllStringSubmatch(inventory, -1)
	if len(entries) != 53 {
		t.Fatalf("inventory: got %d functions, want 53", len(entries))
	}
	parts := []string{"- **In plain words:**", "- **Call:**", "- **Inputs:**", "- **Result:**", "- **Errors:**", "- **Example:**", "- **Method:**"}
	for _, entry := range entries {
		_, section, found := strings.Cut(readme, "\n### `"+entry[2]+"`\n")
		if !found {
			t.Errorf("README.md has no section for %s", entry[2])
			continue
		}
		section, _, _ = strings.Cut(section, "\n### ")
		section, _, _ = strings.Cut(section, "\n## ")
		last := -1
		for _, part := range parts {
			at := strings.Index(section, part)
			if at <= last {
				t.Errorf("%s: part %q is missing or out of order", entry[2], part)
			}
			last = at
		}
		if !strings.Contains(readme, "](#"+strings.ToLower(entry[2])+")") {
			t.Errorf("README.md index does not link to %s", entry[2])
		}
	}
}

// pageExample is a go block of the page and the text block that follows it.
type pageExample struct {
	code, output string
	line         int
}

func pageExamples(readme string) (pairs []pageExample) {
	pattern := regexp.MustCompile("(?m)^[ ]*```go\n((?:.*\n)*?)[ ]*```\n\n[ ]*```text\n((?:.*\n)*?)[ ]*```$")
	for _, at := range pattern.FindAllStringSubmatchIndex(readme, -1) {
		unindent := func(text string) string {
			lines := strings.Split(strings.TrimRight(text, "\n"), "\n")
			for i, line := range lines {
				lines[i] = strings.TrimPrefix(line, "  ")
			}
			return strings.Join(lines, "\n") + "\n"
		}
		pairs = append(pairs, pageExample{
			code:   unindent(readme[at[2]:at[3]]),
			output: unindent(readme[at[4]:at[5]]),
			line:   strings.Count(readme[:at[0]], "\n") + 1,
		})
	}
	return pairs
}

func runPageProgram(t *testing.T, source string) string {
	t.Helper()
	goTool, err := exec.LookPath("go")
	if err != nil {
		goTool = filepath.Join(runtime.GOROOT(), "bin", "go")
	}
	module, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	gomod := "module example\n\ngo 1.24\n\nrequire ricemath.com/astro-obs v0.0.0\n\nreplace ricemath.com/astro-obs => " + module + "\n"
	for name, text := range map[string]string{"go.mod": gomod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	command := exec.Command(goTool, "run", ".")
	command.Dir = dir
	command.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOTOOLCHAIN=local", "GOWORK=off", "CGO_ENABLED=0")
	output, err := command.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, output)
	}
	return string(output)
}

func TestGoReadmeExamplesRun(t *testing.T) {
	// Given the examples of go/README.md, when each is run, then its output equals the text block after it.
	readme := readGoDocFile(t, "go/README.md")
	pairs := pageExamples(readme)
	var snippets []pageExample
	for _, pair := range pairs {
		if strings.HasPrefix(pair.code, "package main") {
			if got := runPageProgram(t, pair.code); got != pair.output {
				t.Errorf("README.md:%d: program output: got %q, want %q", pair.line, got, pair.output)
			}
		} else {
			snippets = append(snippets, pair)
		}
	}
	if len(snippets) < 54 || len(pairs)-len(snippets) < 2 {
		t.Fatalf("README.md examples: got %d snippets and %d programs, want at least 54 and 2", len(snippets), len(pairs)-len(snippets))
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tastroobs \"ricemath.com/astro-obs\"\n)\n\n")
	for i, snippet := range snippets {
		fmt.Fprintf(&program, "func ex%d() {\n\t%s}\n\n", i, strings.TrimSpace(snippet.code)+"\n")
	}
	program.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&program, "\tex%d()\n\tfmt.Println(\"---\")\n", i)
	}
	program.WriteString("}\n")
	outputs := strings.Split(runPageProgram(t, program.String()), "---\n")
	for i, snippet := range snippets {
		if outputs[i] != snippet.output {
			t.Errorf("README.md:%d: output of %s: got %q, want %q", snippet.line, strings.TrimSpace(snippet.code), outputs[i], snippet.output)
		}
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
	if top == nil || top[1] != Version {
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
