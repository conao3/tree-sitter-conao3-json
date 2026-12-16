//! This crate provides Conao3Json language support for the [tree-sitter][] parsing library.
//!
//! Typically, you will use the [LANGUAGE][] constant to add this language to a
//! tree-sitter [Parser][], and then use the parser to parse some code:
//!
//! ```
//! let code = r#"{}
//! "#;
//! let mut parser = tree_sitter::Parser::new();
//! let language = tree_sitter_conao3_json::LANGUAGE;
//! parser
//!     .set_language(&language.into())
//!     .expect("Error loading Conao3Json parser");
//! let tree = parser.parse(code, None).unwrap();
//! assert!(!tree.root_node().has_error());
//! ```
//!
//! [Parser]: https://docs.rs/tree-sitter/*/tree_sitter/struct.Parser.html
//! [tree-sitter]: https://tree-sitter.github.io/

use tree_sitter_language::LanguageFn;

extern "C" {
    fn tree_sitter_conao3_json() -> *const ();
}

/// The tree-sitter [`LanguageFn`][LanguageFn] for this grammar.
///
/// [LanguageFn]: https://docs.rs/tree-sitter-language/*/tree_sitter_language/struct.LanguageFn.html
pub const LANGUAGE: LanguageFn = unsafe { LanguageFn::from_raw(tree_sitter_conao3_json) };

/// The content of the [`node-types.json`][] file for this grammar.
///
/// [`node-types.json`]: https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
pub const NODE_TYPES: &str = include_str!("../../src/node-types.json");

/// Syntax highlighting captures for JSON source.
pub const HIGHLIGHTS_QUERY: &str = include_str!("../../queries/highlights.scm");

#[cfg(test)]
mod tests {
    use tree_sitter::{Parser, Query, QueryCursor, StreamingIterator};

    fn parser() -> Parser {
        let mut parser = Parser::new();
        parser
            .set_language(&super::LANGUAGE.into())
            .expect("Error loading Conao3Json parser");
        parser
    }

    #[test]
    fn parses_json_with_the_existing_named_tree_shape() {
        let mut parser = parser();
        let source = "{\r\n\t\"escaped\\\"key\": [\"\\u0000\", -0.1e+2, false, null]\r\n}";
        let tree = parser.parse(source, None).unwrap();
        assert!(!tree.root_node().has_error());
        assert_eq!(
            tree.root_node().to_sexp(),
            "(source_file (object (string) (array (string) (number) (boolean) (null))))"
        );
    }

    #[test]
    fn marks_invalid_literal_bytes_as_syntax_errors() {
        let mut parser = parser();
        for byte in 0..=31 {
            assert!(
                parser
                    .parse([b'"', byte, b'"'], None)
                    .unwrap()
                    .root_node()
                    .has_error(),
                "accepted unescaped control byte {byte}"
            );
        }
        for input in [b"1\x00".as_slice(), b"1\x0b", b"[1\x0c]"] {
            assert!(
                parser.parse(input, None).unwrap().root_node().has_error(),
                "accepted non-JSON whitespace in {input:?}"
            );
        }
    }

    #[test]
    fn highlights_keys_but_not_string_values_as_properties() {
        let source = br#"{"first":"value","second":2,"nested":{"inner":"end"},"array":["item"]}"#;
        let tree = parser().parse(source, None).unwrap();
        let query = Query::new(&super::LANGUAGE.into(), super::HIGHLIGHTS_QUERY).unwrap();
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.captures(&query, tree.root_node(), source.as_slice());
        let mut properties = Vec::new();
        while let Some((matched, index)) = matches.next() {
            let capture = matched.captures()[*index];
            if query.capture_names()[capture.index as usize] == "property" {
                properties.push(capture.node.utf8_text(source).unwrap());
            }
        }
        assert_eq!(
            properties,
            [
                r#""first""#,
                r#""second""#,
                r#""nested""#,
                r#""inner""#,
                r#""array""#
            ]
        );
    }
}
