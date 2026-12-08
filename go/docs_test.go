package astroobs

import (
	"go/doc"
	"go/parser"
	"go/token"
	"io"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readGoDocFile(t *testing.T, path string) string {
	t.Helper()
	file, err := os.OpenInRoot("..", path)
	if err != nil {
		t.Fatal(err)
	}
	defer func() {
		if closeErr := file.Close(); closeErr != nil {
			t.Errorf("close Go documentation file: %v", closeErr)
		}
	}()
	data, err := io.ReadAll(file)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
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
			t.Fatalf("../docs/go.md:%d: output line: got %q, want %q", line, got, want)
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
