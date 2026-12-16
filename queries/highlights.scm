(string) @string

; A key is the string immediately before an object's colon.
(object (string) @property . ":")

(number) @number
(boolean) @constant.builtin
(null) @constant.builtin

["{" "}" "[" "]"] @punctuation.bracket
[":" ","] @punctuation.delimiter
