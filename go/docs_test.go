package astroobs

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"io"
	"os"
	"strconv"
	"strings"
	"testing"
)

func readGoDocFile(t *testing.T, path string) string {
	t.Helper()
	file, err := os.OpenInRoot("..", path)
	if err != nil {
		t.Fatal(err)
	}
	defer func() { _ = file.Close() }()
	data, err := io.ReadAll(file)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func parseGoDocSource(t *testing.T, path, source string) (*token.FileSet, *ast.File) {
	t.Helper()
	positions := token.NewFileSet()
	file, err := parser.ParseFile(positions, path, source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	return positions, file
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	// Given the marked examples, when the document is read, then code and output agree.
	document := readGoDocFile(t, "docs/go.md")
	source := readGoDocFile(t, "go/example_test.go")
	positions, file := parseGoDocSource(t, "example_test.go", source)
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
	gotLines, wantLines := strings.Split(output, "\n"), strings.Split(expected, "\n")
	firstLine := strings.Count(document[:strings.Index(document, marker)+len(marker)], "\n") + 1
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		var got, want string
		if i < len(gotLines) {
			got = gotLines[i]
		}
		if i < len(wantLines) {
			want = wantLines[i]
		}
		if got != want || (i >= len(gotLines)) != (i >= len(wantLines)) {
			t.Errorf("../docs/go.md:%d: output line %d: got %q, want %q", firstLine+i, i+1, got, want)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	// Given the Rust-to-Go inventory, when the document is read, then each port is named.
	document := readGoDocFile(t, "docs/go.md")
	_, file := parseGoDocSource(t, "snr_test.go", readGoDocFile(t, "go/snr_test.go"))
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
			key, keyOK := entry.Key.(*ast.BasicLit)
			value, valueOK := entry.Value.(*ast.IndexExpr)
			if !keyOK || !valueOK {
				t.Fatal("unexpected inventory entry")
			}
			name, err := strconv.Unquote(key.Value)
			if err != nil {
				t.Fatal(err)
			}
			goName, ok := value.X.(*ast.Ident)
			if !ok {
				t.Fatal("unexpected Go function in inventory")
			}
			for _, required := range []string{name, goName.Name} {
				if !strings.Contains(document, "`"+required+"`") {
					t.Errorf("document does not name %s", required)
				}
			}
			count++
			return false
		})
	}
	if count != 53 {
		t.Errorf("inventory: got %d functions, want 53", count)
	}
}
