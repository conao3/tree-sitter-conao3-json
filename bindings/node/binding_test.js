const assert = require("node:assert");
const { test } = require("node:test");

const Parser = require("tree-sitter");

// Resolve the package root so that the "main" entry of package.json is covered.
const language = require("../..");

test("can load grammar", () => {
  const parser = new Parser();
  assert.doesNotThrow(() => parser.setLanguage(language));
});

test("parses JSON", () => {
  const parser = new Parser();
  parser.setLanguage(language);
  const { rootNode } = parser.parse('{"key": [1, null]}');
  assert.strictEqual(rootNode.hasError, false);
  assert.strictEqual(
    rootNode.toString(),
    "(source_file (object (string) (array (number) (null))))",
  );
  assert.strictEqual(parser.parse("[1,]").rootNode.hasError, true);
});

test("exposes node type information", () => {
  const object = language.nodeTypeInfo.find(({ type }) => type === "object");
  assert.strictEqual(object.children.multiple, true);
});
