// Package fixture reads the shared tab-separated oracle tables.
package fixture

import (
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
)

// Table holds the column names and equally sized data rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines, reads the header, and validates each row width.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		return nil, fmt.Errorf("read fixtures: %w", err)
	}
	return Parse(data)
}

// Parse reads a table from the bytes of a fixture file.
func Parse(data []byte) (*Table, error) {
	table := &Table{}
	lines := strings.Split(strings.TrimSuffix(string(data), "\n"), "\n")
	for i, line := range lines {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("fixture line %d: empty header", i+1)
			}
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", i+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture header missing")
	}
	return table, nil
}

// Col returns the index of name, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number, including nan and signed infinities; a dash is absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, ok, err := Float(item)
		if err != nil {
			return nil, fmt.Errorf("fixture list item %d: %w", i, err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list item %d: absent number", i)
		}
		values[i] = value
	}
	return values, nil
}
