// Package fixture reads the shared, generated astronomy reference tables.
package fixture

import (
	"bufio"
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table contains tab-separated column names and unparsed rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read loads a table, ignoring comments and rejecting inconsistent row widths.
func Read(path string) (*Table, error) {
	dir, name := filepath.Split(path)
	if dir == "" {
		dir = "."
	}
	f, err := os.OpenInRoot(dir, name)
	if err != nil {
		return nil, fmt.Errorf("open fixture: %w", err)
	}
	table, readErr := readTable(bufio.NewScanner(f))
	closeErr := f.Close()
	if readErr != nil {
		return nil, readErr
	}
	if closeErr != nil {
		return nil, fmt.Errorf("close fixture: %w", closeErr)
	}
	return table, nil
}

// Parse reads a table from memory with the same rules as Read.
func Parse(data []byte) (*Table, error) {
	return readTable(bufio.NewScanner(bytes.NewReader(data)))
}

func readTable(scanner *bufio.Scanner) (*Table, error) {
	table := &Table{}
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		switch {
		case table.Columns == nil:
			table.Columns = fields
		case len(fields) != len(table.Columns):
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line, len(fields), len(table.Columns))
		default:
			table.Rows = append(table.Rows, fields)
		}
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture has no header")
	}
	return table, nil
}

// Col returns the column index, or -1 if name is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a numeric field; a dash indicates an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash indicates an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	parts := strings.Split(field, sep)
	values := make([]float64, 0, len(parts))
	for _, part := range parts {
		v, ok, err := Float(part)
		if err != nil {
			return nil, fmt.Errorf("fixture list: %w", err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list contains a missing value")
		}
		values = append(values, v)
	}
	return values, nil
}
