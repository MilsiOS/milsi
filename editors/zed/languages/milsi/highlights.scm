; Default for every name, the more specific rules below override it
(identifier) @variable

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

"fn" @keyword.function

; Built-in constants
[
  "true"
  "false"
] @boolean

; Comments
(line_comment) @comment
(block_comment) @comment

; Strings
(string) @string
(escape_sequence) @string.escape
(format_placeholder) @string.special
(string_brace) @string.special

; Numbers
(integer) @number
(float) @number.float

; Functions
(function_declaration
  name: (identifier) @function.definition)

(call_expression
  function: (identifier) @function.call)

(call_expression
  function: (identifier) @function.builtin
  (#match? @function.builtin "^(print|input|len|type|str|int|float|bool|abs|sqrt|min|max|push|first|last)$"))

; Variables
(parameter_list
  (identifier) @variable.parameter)

(let_statement
  name: (identifier) @variable)

(assignment_expression
  target: (identifier) @variable)

; Operators
(binary_expression
  operator: _ @operator)

(assignment_expression
  operator: _ @operator)

(unary_expression
  operator: _ @operator)

; Indexing
(index_expression
  "[" @punctuation.bracket
  "]" @punctuation.bracket)

; Punctuation
[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

[
  ","
  ";"
] @punctuation.delimiter
