<p align="center"><img src="docs/assets/banner.png" alt="tree-sitter-conao3-json: A Tree-sitter grammar that parses JSON files for editors and code tools" width="880"></p>

<p align="center"><strong>A Tree-sitter grammar that parses JSON files for editors and code tools</strong></p>

<p align="center"><a href="https://github.com/conao3/tree-sitter-conao3-json/stargazers"><img src="https://img.shields.io/github/stars/conao3/tree-sitter-conao3-json?style=flat" alt="GitHub stars"></a></p>

<p align="center"><a href="#installation">Installation</a> | <a href="#usage">Usage</a> | <a href="#development">Development</a> | <a href="#license">License</a></p>

<h1>tree-sitter-conao3-json</h1>

A Tree-sitter grammar for parsing JSON files.

## Overview

This project provides a Tree-sitter parser for JSON, enabling fast and accurate syntax analysis for editors, code analysis tools, and other applications that require structured parsing.

## Features

- JSON syntax for objects, arrays, strings, numbers, booleans, and null
- Syntax highlighting for object keys, values, and punctuation
- Language bindings for C, Go, Node.js, Python, Rust, and Swift
- Incremental parsing for efficient re-parsing on edits

## Installation

Install the bindings directly from this repository. The Node.js and Rust
bindings compile the parser, so they require a C toolchain.

### Node.js

```bash
npm install tree-sitter github:conao3/tree-sitter-conao3-json
```

### Rust

Add to your `Cargo.toml`:

```toml
[dependencies]
tree-sitter = "0.27.3"
tree-sitter-conao3-json = { git = "https://github.com/conao3/tree-sitter-conao3-json" }
```

### Building from Source

```bash
git clone https://github.com/conao3/tree-sitter-conao3-json.git
cd tree-sitter-conao3-json
npm ci
npm run generate
```

## Usage

### Node.js

```javascript
const Parser = require('tree-sitter');
const Json = require('tree-sitter-conao3-json');

const parser = new Parser();
parser.setLanguage(Json);

const tree = parser.parse('{"key": "value"}');
console.log(tree.rootNode.toString());
```

### Rust

```rust
use tree_sitter::Parser;

fn main() {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_conao3_json::LANGUAGE.into()).unwrap();

    let tree = parser.parse(r#"{"key": "value"}"#, None).unwrap();
    println!("{}", tree.root_node().to_sexp());
}
```

### Syntax highlighting

The CLI uses the bundled query when highlighting a JSON file from this checkout:

```bash
tree-sitter highlight example.json
```

Editors can load [queries/highlights.scm](queries/highlights.scm) directly. Rust
consumers can use the same query via `tree_sitter_conao3_json::HIGHLIGHTS_QUERY`,
and Python consumers via `tree_sitter_conao3_json.HIGHLIGHTS_QUERY`.

### Syntax errors

Tree-sitter recovers from malformed input and still returns a tree. Check the
root node for errors (`has_error()` in Rust) before treating the input as valid.
This grammar recognizes JSON, not JSONC or JSON5: it rejects comments, trailing
commas, invalid escapes, leading plus signs, and leading zeroes on integers.
Every string and number, including its escapes or exponent, is a single token.

## Development

### Running Tests

```bash
npm test
npm run test:node
cargo test
go test ./...
```

`npm ci` compiles the Node.js addon that `npm run test:node` loads. To test the
Python binding, install the package with its `core` extra and run its tests:

```bash
python -m venv .venv
.venv/bin/pip install '.[core]'
.venv/bin/python -m unittest discover -s bindings/python/tests
```

If the Tree-sitter CLI is already installed, `tree-sitter test` runs the
corpus without downloading any dependencies.

### Generating the Parser

```bash
npm run generate
```

Commit the regenerated files in `src` together with grammar changes; CI rejects
a checked-in parser that differs from the generator output.

The checked-in parser can be built with Make or CMake.
CMake requires the CLI only to generate an alternate ABI or run its test target.

## License

Apache-2.0

## Author

Naoya Yamashita ([@conao3](https://github.com/conao3))
