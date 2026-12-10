// Package fixture reads the shared generated reference tables without changing tolerances.
package fixture

import (
	"errors"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
)

// Table holds the header and tab-separated rows of a reference table.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read loads a table, ignoring comment lines and rejecting inconsistent row widths.
func Read(path string) (*Table, error) {
	file, err := os.OpenInRoot(filepath.Dir(path), filepath.Base(path))
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	data, readErr := io.ReadAll(file)
	if err := errors.Join(readErr, file.Close()); err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	return Parse(data)
}

// Parse reads a table from bytes with the rules of Read.
func Parse(data []byte) (*Table, error) {
	table := &Table{}
	for line, text := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		text = strings.TrimSuffix(text, "\r")
		if strings.HasPrefix(text, "#") {
			continue
		}
		if text == "" && table.Columns == nil {
			return nil, fmt.Errorf("fixture line %d: missing header", line+1)
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture line %d: got %d fields, want %d", line+1, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture: missing header")
	}
	return table, nil
}

// Col returns the index of a column, or -1 if it is absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a numeric field; a dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; a dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, text := range fields {
		v, ok, err := Float(text)
		if err != nil {
			return nil, fmt.Errorf("fixture list element %d: %w", i+1, err)
		}
		if !ok {
			return nil, fmt.Errorf("fixture list element %d: missing value", i+1)
		}
		values[i] = v
	}
	return values, nil
}
