from unittest import TestCase

import tree_sitter
import tree_sitter_conao3_json


class TestLanguage(TestCase):
    def setUp(self):
        self.language = tree_sitter.Language(tree_sitter_conao3_json.language())

    def test_can_parse_json(self):
        parser = tree_sitter.Parser(self.language)
        self.assertFalse(parser.parse(b'{"key": [1, null]}').root_node.has_error)
        self.assertTrue(parser.parse(b"[1,]").root_node.has_error)

    def test_highlights_query_matches_grammar(self):
        query = tree_sitter.Query(
            self.language, tree_sitter_conao3_json.HIGHLIGHTS_QUERY
        )
        self.assertGreater(query.pattern_count, 0)

    def test_unknown_attribute_is_rejected(self):
        with self.assertRaises(AttributeError):
            tree_sitter_conao3_json.UNKNOWN_QUERY
