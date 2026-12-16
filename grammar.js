/**
 * @file JSON parser
 * @author Naoya Yamashita <conao3@gmail.com>
 * @license Apache-2.0
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

function sep(rule, separator) {
  return optional(seq(rule, repeat(seq(separator, rule))));
}

module.exports = grammar({
  name: "conao3_json",

  // JSON permits only these four whitespace characters between tokens.
  extras: _ => [/[ \t\r\n]/],

  rules: {
    source_file: $ => $._value,

    _value: $ => choice(
      $.object,
      $.array,
      $.string,
      $.number,
      $.boolean,
      $.null,
    ),

    object: $ => seq('{', sep(seq($.string, ':', $._value), ','), '}'),
    array: $ => seq('[', sep($._value, ','), ']'),

    // Keep each literal a single token so that extras cannot appear inside it.
    string: _ => /"(?:[^"\\\x00-\x1F]|\\(?:["\\/bfnrt]|u[0-9a-fA-F]{4}))*"/,
    number: _ => /-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/,

    boolean: _ => choice('true', 'false'),
    null: _ => 'null',
  },
});
