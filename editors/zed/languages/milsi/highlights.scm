; Keywords
[
  "fn"
  "let"
  "mut"
  "if"
  "else"
  "while"
  "return"
  "break"
  "continue"
] @keyword

[
  "true"
  "false"
] @constant.builtin

; Comments
(line_comment) @comment
(block_comment) @comment

; Strings
(string) @string
(escape_sequence) @string.escape
(format_placeholder) @string.special

; Numbers
(integer) @number
(float) @number.float

; Functions
(function_declaration name: (identifier) @function)
(call_expression function: (identifier) @function)

; Variables
(parameter_list (identifier) @variable.parameter)
(let_statement name: (identifier) @variable)
(assignment_expression target: (identifier) @variable)
(identifier) @variable

; Operators
(binary_expression operator: _ @operator)
(assignment_expression operator: _ @operator)
(unary_expression operator: _ @operator)

; Punctuation
["(" ")" "[" "]" "{" "}"] @punctuation.bracket
["," ";"] @punctuation.delimiter
