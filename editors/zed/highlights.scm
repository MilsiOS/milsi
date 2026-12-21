; Keywords
(keyword) @keyword

(fn) @keyword
(let) @keyword
(mut) @keyword
(if) @keyword
(else) @keyword
(while) @keyword
(return) @keyword
(break) @keyword
(continue) @keyword
(true) @keyword.boolean
(false) @keyword.boolean

; Built-in functions
(function_call function: (identifier) @function.builtin)

; User-defined functions
(function_declaration name: (identifier) @function)
(call_expression function: (identifier) @function)

; Variables and identifiers
(identifier) @variable
(assignment_target left: (identifier) @variable)

; Types and literals
(integer_literal) @number
(float_literal) @number
(string_literal) @string
(escape_sequence) @string.escape
(boolean_literal) @boolean
(unit_literal) @constant

; Operators
(assignment_expression operator: (operator) @operator)
(logical_or_expression operator: (operator) @operator)
(logical_and_expression operator: (operator) @operator)
(equality_expression operator: (operator) @operator)
(comparison_expression operator: (operator) @operator)
(additive_expression operator: (operator) @operator)
(multiplicative_expression operator: (operator) @operator)
(unary_expression operator: (operator) @operator)

; Punctuation
("{" @punctuation.bracket)
("}" @punctuation.bracket)
("(" @punctuation.bracket)
(")" @punctuation.bracket)
(";" @punctuation.delimiter)
("," @punctuation.delimiter)
("=" @operator)

; Comments
(block_comment) @comment
(line_comment) @comment

; String content
(string_content) @string
