module.exports = grammar({
  name: 'milsi',

  extras: $ => [/\s/, $.line_comment, $.block_comment],

  word: $ => $.identifier,

  rules: {
    program: $ => repeat($._statement),

    _statement: $ => choice(
      $.function_declaration,
      $.let_statement,
      $.if_statement,
      $.while_statement,
      $.return_statement,
      $.break_statement,
      $.continue_statement,
      $.block,
      $.expression_statement,
    ),

    function_declaration: $ => seq(
      'fn',
      field('name', $.identifier),
      field('parameters', $.parameter_list),
      field('body', $.block),
    ),

    parameter_list: $ => seq(
      '(',
      optional(seq($.identifier, repeat(seq(',', $.identifier)))),
      ')',
    ),

    let_statement: $ => seq(
      'let',
      optional('mut'),
      field('name', $.identifier),
      '=',
      field('value', $._expression),
      optional(';'),
    ),

    if_statement: $ => seq(
      'if',
      field('condition', $._expression),
      field('consequence', $.block),
      repeat($.else_if_clause),
      optional($.else_clause),
    ),

    else_if_clause: $ => seq(
      'else',
      'if',
      field('condition', $._expression),
      field('consequence', $.block),
    ),

    else_clause: $ => seq('else', field('alternative', $.block)),

    while_statement: $ => seq(
      'while',
      field('condition', $._expression),
      field('body', $.block),
    ),

    return_statement: $ => prec.right(seq(
      'return',
      optional($._expression),
      optional(';'),
    )),

    break_statement: $ => seq('break', optional(';')),

    continue_statement: $ => seq('continue', optional(';')),

    block: $ => seq('{', repeat($._statement), '}'),

    expression_statement: $ => seq($._expression, optional(';')),

    _expression: $ => choice(
      $.assignment_expression,
      $.binary_expression,
      $.unary_expression,
      $._primary,
    ),

    assignment_expression: $ => prec.right(1, seq(
      field('target', $.identifier),
      field('operator', choice('=', '+=', '-=', '*=', '/=', '%=')),
      field('value', $._expression),
    )),

    binary_expression: $ => choice(
      prec.left(2, seq(field('left', $._expression), field('operator', '||'), field('right', $._expression))),
      prec.left(3, seq(field('left', $._expression), field('operator', '&&'), field('right', $._expression))),
      prec.left(4, seq(field('left', $._expression), field('operator', choice('==', '!=')), field('right', $._expression))),
      prec.left(5, seq(field('left', $._expression), field('operator', choice('<', '<=', '>', '>=')), field('right', $._expression))),
      prec.left(6, seq(field('left', $._expression), field('operator', choice('+', '-')), field('right', $._expression))),
      prec.left(7, seq(field('left', $._expression), field('operator', choice('*', '/', '%')), field('right', $._expression))),
    ),

    unary_expression: $ => prec(8, seq(
      field('operator', choice('-', '!')),
      field('operand', $._expression),
    )),

    _primary: $ => choice(
      $.integer,
      $.float,
      $.string,
      $.boolean,
      $.array,
      $.call_expression,
      $.index_expression,
      $.parenthesized_expression,
      $.identifier,
    ),

    call_expression: $ => prec(10, seq(
      field('function', $.identifier),
      field('arguments', $.argument_list),
    )),

    argument_list: $ => seq(
      '(',
      optional(seq($._expression, repeat(seq(',', $._expression)))),
      ')',
    ),

    index_expression: $ => prec(11, seq(
      field('object', $.identifier),
      '[',
      field('index', $._expression),
      ']',
    )),

    array: $ => seq(
      '[',
      optional(seq($._expression, repeat(seq(',', $._expression)))),
      ']',
    ),

    parenthesized_expression: $ => seq('(', $._expression, ')'),

    boolean: $ => choice('true', 'false'),

    integer: _ => token(/\d+/),

    float: _ => token(/\d+\.\d*|\.\d+/),

    string: $ => seq(
      '"',
      repeat(choice(
        $.escape_sequence,
        $.format_placeholder,
        $.string_brace,
        $.string_content,
      )),
      '"',
    ),

    string_content: _ => token.immediate(prec(1, /[^"\\{}]+/)),

    string_brace: _ => token.immediate(prec(2, choice('{{', '}}', '{', '}'))),

    format_placeholder: _ => token.immediate(prec(3, '{}')),

    escape_sequence: _ => token.immediate(seq(
      '\\',
      choice(/u\{[0-9a-fA-F]+\}/, /[nrt\\"'{}0]/),
    )),

    identifier: _ => token(/([a-zA-Z_]|[^\x00-\x7F])([a-zA-Z0-9_]|[^\x00-\x7F])*/),

    line_comment: _ => token(seq('//', /[^\n]*/)),

    block_comment: _ => token(seq('/*', /[^*]*\*+([^/*][^*]*\*+)*/, '/')),
  },
});
