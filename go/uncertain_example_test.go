package astroobs_test

import (
	"fmt"
	"os"
	"strings"
	"testing"

	astroobs "ricemath.com/astro-obs"
)

func ExampleAirmassPlaneParallelU() {
	// uncertain-docs:start
	plain, err := astroobs.AirmassPlaneParallel(0.5)
	if err != nil {
		panic(err)
	}
	zenith, err := astroobs.NewMeasured(0.5, 0.01)
	if err != nil {
		panic(err)
	}
	result, err := astroobs.AirmassPlaneParallelU(zenith)
	if err != nil {
		panic(err)
	}
	fmt.Printf("plain: %.6f\n", plain)
	fmt.Printf("uncertain: %.6f +/- %.6f\n", result.Value, result.StdDev)
	// uncertain-docs:end

	// Output:
	// plain: 1.139494
	// uncertain: 1.139494 +/- 0.006225
}

// Given go/uncertain_example_test.go and docs/go.md, when the page is read, then the marked code is in a go block of the page.
func TestDocsGoHoldsTheUncertainExample(t *testing.T) {
	src, err := os.ReadFile("uncertain_example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	doc, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Skip("repository page not present")
	}
	_, body, _ := strings.Cut(string(src), "// uncertain-docs:start\n")
	body, _, _ = strings.Cut(body, "\t// uncertain-docs:end")
	var code strings.Builder
	for _, line := range strings.Split(strings.TrimRight(body, "\n\t "), "\n") {
		code.WriteString(strings.TrimPrefix(line, "\t") + "\n")
	}
	if !strings.Contains(string(doc), "```go\n"+code.String()+"```") {
		t.Fatal("marked code is absent from a go block of docs/go.md")
	}
}
