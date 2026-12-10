package finitefieldscodes

import (
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func readDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// docExampleBlocks checks exact blocks and reports the document line that differs.
func docExampleBlocks(doc, source string) error {
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	_, output, ok := strings.Cut(doc, marker)
	if !ok {
		return fmt.Errorf("docs/go.md: missing expected output block")
	}
	actual, _, ok := strings.Cut(output, "\n```")
	if !ok {
		return fmt.Errorf("docs/go.md: unclosed expected output block")
	}
	var expected []string
	count := 0
	for _, part := range strings.Split(source, "// docs:start\n")[1:] {
		code, rest, found := strings.Cut(part, "// docs:end")
		if !found {
			return fmt.Errorf("example_test.go: missing docs:end")
		}
		code = strings.TrimRight(code, "\t\n")
		lines := strings.Split(code, "\n")
		for i, line := range lines {
			lines[i] = strings.TrimPrefix(line, "\t")
		}
		if !strings.Contains(doc, "```go\n"+strings.Join(lines, "\n")+"\n```") {
			return fmt.Errorf("docs/go.md: missing exact Go block %d", count+1)
		}
		_, comments, found := strings.Cut(rest, "// Output:\n")
		if !found {
			return fmt.Errorf("example_test.go: missing Output")
		}
		for _, line := range strings.Split(comments, "\n") {
			line = strings.TrimSpace(line)
			if !strings.HasPrefix(line, "//") {
				break
			}
			expected = append(expected, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
		}
		count++
	}
	if count != 2 {
		return fmt.Errorf("example_test.go: got %d marked examples, want 2", count)
	}
	want := strings.Join(expected, "\n")
	if actual != want {
		line := strings.Count(doc[:len(doc)-len(output)], "\n") + 1
		gotLines := strings.Split(actual, "\n")
		for i, value := range expected {
			if i >= len(gotLines) || gotLines[i] != value {
				return fmt.Errorf("docs/go.md:%d: output line %d: want %q", line+i, i+1, value)
			}
		}
		return fmt.Errorf("docs/go.md:%d: extra output lines", line+len(expected))
	}
	return nil
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	source := readDocFile(t, "example_test.go")
	if err := docExampleBlocks(doc, source); err != nil {
		t.Fatal(err)
	}
	// Given a changed first output line, the same checker must name its document line.
	changed := strings.Replace(doc, "```text\nIsPrime(0) = false", "```text\nIsPrime(0) = true", 1)
	if changed == doc {
		t.Fatal("IsPrime output missing")
	}
	if err := docExampleBlocks(changed, source); err == nil || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output was not diagnosed: %v", err)
	}
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results", "Tests", "Example"} {
		if !strings.Contains(doc, "\n## "+section+"\n") {
			t.Errorf("missing section %s", section)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("unfinished document")
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	file, err := parser.ParseFile(token.NewFileSet(), "weights_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	// Read the existing parity map, so additions cannot silently escape the document check.
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		count := 0
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			name, ok := pair.Value.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing %s", name.Name)
				}
			}
			return true
		})
		if count < 57 {
			t.Fatalf("function parity map has %d functions, want at least 57", count)
		}
		return
	}
	t.Fatal("function parity map not found")
}
