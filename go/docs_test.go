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

func TestGoReadmeHasSectionsInOrder(t *testing.T) {
	doc := readDocFile(t, "README.md")
	last := -1
	for _, head := range []string{"# finitefieldscodes, for Go\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n"} {
		at := strings.Index(doc, "\n"+head)
		if strings.HasPrefix(doc, head) {
			at = 0
		}
		if at < 0 || at <= last {
			t.Fatalf("README.md: section %q missing or out of order", strings.TrimSpace(head))
		}
		last = at
	}
	badge := "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/finite-fields-codes.svg)](https://pkg.go.dev/ricemath.com/finite-fields-codes)"
	if !strings.Contains(doc, badge) {
		t.Error("README.md: missing badge")
	}
}

// exampleOutputLines reads the lines of the Output comment after an example body.
func exampleOutputLines(rest string) ([]string, error) {
	_, comments, ok := strings.Cut(rest, "// Output:\n")
	if !ok {
		return nil, fmt.Errorf("example_test.go: missing Output")
	}
	var want []string
	for _, line := range strings.Split(comments, "\n") {
		line = strings.TrimSpace(line)
		if !strings.HasPrefix(line, "//") {
			break
		}
		want = append(want, strings.TrimPrefix(strings.TrimPrefix(line, "//"), " "))
	}
	return want, nil
}

// readmeGoBody returns the README go block without the package, import and func main lines.
func readmeGoBody(doc string) ([]string, error) {
	_, goBlock, ok := strings.Cut(doc, "```go\n")
	if !ok {
		return nil, fmt.Errorf("README.md: missing go block")
	}
	goBlock, _, _ = strings.Cut(goBlock, "\n```")
	var body []string
	for _, line := range strings.Split(goBlock, "\n") {
		if strings.HasPrefix(line, "package main") || strings.HasPrefix(line, "import") ||
			strings.HasPrefix(line, "func main") || strings.HasPrefix(line, "\tfinitefieldscodes \"") ||
			line == "\t\"fmt\"" || line == ")" || line == "}" || line == "" {
			continue
		}
		body = append(body, strings.TrimPrefix(line, "\t"))
	}
	return body, nil
}

// readmeExampleError compares the README example with the first marked example.
func readmeExampleError(doc, source string) error {
	_, part, ok := strings.Cut(source, "// docs:start\n")
	if !ok {
		return fmt.Errorf("example_test.go: missing docs:start")
	}
	code, rest, ok := strings.Cut(part, "// docs:end")
	if !ok {
		return fmt.Errorf("example_test.go: missing docs:end")
	}
	lines := strings.Split(strings.TrimRight(code, "\t\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "\t")
	}
	body, err := readmeGoBody(doc)
	if err != nil {
		return err
	}
	if strings.Join(body, "\n") != strings.Join(lines, "\n") {
		return fmt.Errorf("README.md: go block differs from the first marked example")
	}
	want, err := exampleOutputLines(rest)
	if err != nil {
		return err
	}
	_, text, ok := strings.Cut(doc, "```text\n")
	if !ok {
		return fmt.Errorf("README.md: missing text block")
	}
	text, _, _ = strings.Cut(text, "\n```")
	got := strings.Split(text, "\n")
	for i, value := range want {
		if i >= len(got) || got[i] != value {
			return fmt.Errorf("README.md: output line %d: want %q", i+1, value)
		}
	}
	if len(got) != len(want) {
		return fmt.Errorf("README.md: output line %d: extra line", len(want)+1)
	}
	return nil
}

func TestGoReadmeHoldsTheExample(t *testing.T) {
	doc := readDocFile(t, "README.md")
	source := readDocFile(t, "example_test.go")
	if err := readmeExampleError(doc, source); err != nil {
		t.Fatal(err)
	}
	changed := strings.Replace(doc, "```text\nIsPrime(0) = false", "```text\nIsPrime(0) = true", 1)
	if err := readmeExampleError(changed, source); err == nil || !strings.Contains(err.Error(), "output line 1") {
		t.Fatalf("changed output was not diagnosed: %v", err)
	}
}

func TestGoDocLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		doc := readDocFile(t, name)
		for _, part := range strings.Split(doc, "](")[1:] {
			link, _, _ := strings.Cut(part, ")")
			link, _, _ = strings.Cut(link, "#")
			if link == "" || strings.HasPrefix(link, "https://") {
				continue
			}
			if strings.Contains(link, "://") || strings.HasPrefix(link, "/") || strings.HasPrefix(link, "..") {
				t.Errorf("%s: link %q is not relative or https", name, link)
				continue
			}
			if _, err := os.Stat(link); err != nil {
				t.Errorf("%s: link %q: %v", name, link, err)
			}
		}
	}
}

func TestGoChangelogTopVersion(t *testing.T) {
	doc := readDocFile(t, "CHANGELOG.md")
	_, rest, ok := strings.Cut(doc, "\n## [")
	if !ok {
		t.Fatal("CHANGELOG.md: no version entry")
	}
	top, _, _ := strings.Cut(rest, "]")
	if top != Version {
		t.Fatalf("CHANGELOG.md: top version %q, want %q", top, Version)
	}
	if !strings.Contains(doc, "`go/v<version>`") {
		t.Error("CHANGELOG.md: missing tag form")
	}
}

func TestGoFolderHasNoReplaceLine(t *testing.T) {
	module := "ricemath.com/finite-fields-codes"
	old := "github.com/ricemath/ricemath-finite-fields-codes" + "-rust/go"
	var visit func(dir string)
	visit = func(dir string) {
		entries, err := os.ReadDir(dir)
		if err != nil {
			t.Fatal(err)
		}
		for _, entry := range entries {
			path := filepath.Join(dir, entry.Name())
			if entry.IsDir() {
				visit(path)
				continue
			}
			if strings.HasSuffix(path, "_test.go") {
				continue
			}
			data := readDocFile(t, path)
			if strings.Contains(data, old) {
				t.Errorf("%s names the old path", path)
			}
			for _, line := range strings.Split(data, "\n") {
				if strings.Contains(line, "replace") && strings.Contains(line, module) {
					t.Errorf("%s: replace line for the module: %q", path, line)
				}
			}
		}
	}
	visit(".")
}
