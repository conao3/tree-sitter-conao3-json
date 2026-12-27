<p align="center"><img src="docs/assets/banner.png" alt="tree-sitter-conao3-json: A Tree-sitter grammar that parses JSON files for editors and code tools" width="880"></p>

<p align="center"><strong>A Tree-sitter grammar that parses JSON files for editors and code tools</strong></p>

<p align="center"><a href="https://github.com/conao3/tree-sitter-conao3-json/stargazers"><img src="https://img.shields.io/github/stars/conao3/tree-sitter-conao3-json?style=flat" alt="GitHub stars"></a></p>

<p align="center"><a href="#quick-start">Quick Start</a> | <a href="#example">Example</a> | <a href="#grammar-rules">Grammar Rules</a> | <a href="#license">License</a></p>

# tree-sitter-conao3-json

Editors, linters, and code tools often need a strict JSON parser that rejects non-standard extensions rather than accepting relaxed syntax silently. `tree-sitter-conao3-json` provides the `conao3_json` Tree-sitter grammar, syntax highlighting queries, and multi-language bindings.

## Quick start

Install directly from GitHub:

```bash
# Node.js
npm install tree-sitter github:conao3/tree-sitter-conao3-json
```

For Rust, add `tree-sitter` and the Git dependency in `Cargo.toml`:

```toml
[dependencies]
tree-sitter = "0.27.3"
tree-sitter-conao3-json = { git = "https://github.com/conao3/tree-sitter-conao3-json" }
```

To build the generated parser locally from source:

```bash
git clone https://github.com/conao3/tree-sitter-conao3-json.git
cd tree-sitter-conao3-json
npm ci && npm run generate
```

## Example

Parse a JSON document in Node.js and print its syntax tree:

```js
const Parser = require("tree-sitter");
const Json = require("tree-sitter-conao3-json");

const parser = new Parser();
parser.setLanguage(Json);

const tree = parser.parse('{"name": "conao3", "count": 42}');
console.log(tree.rootNode.toString());
```

Example output:

```lisp
(document (object (pair key: (string (string_content)) value: (string (string_content))) (pair key: (string (string_content)) value: (number))))
```

## Grammar rules

- Enforces strict JSON syntax: rejects comments, trailing commas, invalid escape sequences, leading plus signs, and leading zeroes on integers.
- Includes `queries/highlights.scm` for editor syntax highlighting.
- Ships language bindings for C, Go, Node, Python, Rust, and Swift.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
