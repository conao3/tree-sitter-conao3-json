package tree_sitter_conao3_json_test

import (
	"testing"

	tree_sitter_conao3_json "github.com/conao3/tree-sitter-conao3-json/bindings/go"
	tree_sitter "github.com/tree-sitter/go-tree-sitter"
)

func TestCanParseJSON(t *testing.T) {
	parser := tree_sitter.NewParser()
	defer parser.Close()
	language := tree_sitter.NewLanguage(tree_sitter_conao3_json.Language())
	if err := parser.SetLanguage(language); err != nil {
		t.Fatalf("Error loading Conao3Json grammar: %v", err)
	}
	for source, wantError := range map[string]bool{
		`{"key": [1, null]}`: false,
		`[1,]`:               true,
	} {
		tree := parser.Parse([]byte(source), nil)
		if got := tree.RootNode().HasError(); got != wantError {
			t.Errorf("HasError() for %s = %v, want %v", source, got, wantError)
		}
		tree.Close()
	}
}
