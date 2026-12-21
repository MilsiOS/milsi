module.exports = grammar({
  name: 'milsi',

  conflicts: $ => [
    [$.expression, $.call_expression],
    [$.expression, $.assignment_expression],
  ],

  inline: $ => [
    $._primary_expression,
  ],

  rules: {
    program: $ => $.repeat($._statement),

    _statement: $ => $.choice(
      $.function_declaration,
      $.let_statement,
      $.if_statement,
      $.while_statement,
      $.return_statement,
      $.break_statement,
      $.continue_statement,
      $.block_statement,
      $.expression_statement,
    ),

    function_declaration: $ => $.seq(
      'fn',
      $.field('name', $.identifier),
      $.field('parameters', $.parameter_list),
      $.field('body', $.block),
    ),

    parameter_list: $ => $.seq(
      '(',
      $.optional($.commaSep1($, $.identifier)),
      ')',
    ),

    let_statement: $ => $.seq(
      'let',
      $.optional('mut'),
      $.field('name', $.identifier),
      '=',
      $.field('value', $.expression),
      $.optional(';'),
    ),

    if_statement: $ => $.seq(
      'if',
      $.field('condition', $.expression),
      $.field('consequence', $.block),
      $.repeat($.else_if_clause),
      $.optional($.else_clause),
    ),

    else_if_clause: $ => $.seq(
      'else if',
      $.field('condition', $.expression),
      $.field('consequence', $.block),
    ),

    else_clause: $ => $.seq(
      'else',
      $.field('alternative', $.block),
    ),

    while_statement: $ => $.seq(
      'while',
      $.field('condition', $.expression),
      $.field('body', $.block),
    ),

    return_statement: $ => $.seq(
      'return',
      $.optional($.expression),
      $.optional(';'),
    ),

    break_statement: $ => $.seq(
      'break',
      $.optional(';'),
    ),

    continue_statement: $ => $.seq(
      'continue',
      $.optional(';'),
    ),

    block_statement: $ => $.block,

    block: $ => $.seq(
      '{',
      $.repeat($._statement),
      '}',
    ),

    expression_statement: $ => $.seq(
      $.expression,
      $.optional(';'),
    ),

    expression: $ => $.choice(
      $.assignment_expression,
      $.logical_or_expression,
    ),

    assignment_expression: $ => $.choice(
      $.seq(
        $.field('left', $.assignment_target),
        $.field('operator', $.choice('=', '+=', '-=', '*=', '/=', '%=')),
        $.field('right', $.expression),
      ),
      $.logical_or_expression,
    ),

    assignment_target: $ => $.choice(
      $.identifier,
    ),

    logical_or_expression: $ => $.choice(
      $.prec.right($.seq(
        $.field('left', $.logical_or_expression),
        $.field('operator', '||'),
        $.field('right', $.logical_and_expression),
      )),
      $.logical_and_expression,
    ),

    logical_and_expression: $ => $.choice(
      $.prec.right($.seq(
        $.field('left', $.logical_and_expression),
        $.field('operator', '&&'),
        $.field('right', $.equality_expression),
      )),
      $.equality_expression,
    ),

    equality_expression: $ => $.choice(
      $.prec.left($.seq(
        $.field('left', $.equality_expression),
        $.field('operator', $.choice('==', '!=')),
        $.field('right', $.comparison_expression),
      )),
      $.comparison_expression,
    ),

    comparison_expression: $ => $.choice(
      $.prec.left($.seq(
        $.field('left', $.comparison_expression),
        $.field('operator', $.choice('<', '<=', '>', '>=')),
        $.field('right', $.additive_expression),
      )),
      $.additive_expression,
    ),

    additive_expression: $ => $.choice(
      $.prec.left($.seq(
        $.field('left', $.additive_expression),
        $.field('operator', $.choice('+', '-')),
        $.field('right', $.multiplicative_expression),
      )),
      $.multiplicative_expression,
    ),

    multiplicative_expression: $ => $.choice(
      $.prec.left($.seq(
        $.field('left', $.multiplicative_expression),
        $.field('operator', $.choice('*', '/', '%')),
        $.field('right', $.unary_expression),
      )),
      $.unary_expression,
    ),

    unary_expression: $ => $.choice(
      $.prec('unary', $.seq(
        $.field('operator', $.choice('-', '!')),
        $.field('operand', $.unary_expression),
      )),
      $.call_expression,
    ),

    call_expression: $ => $.seq(
      $.field('function', $.identifier),
      '(',
      $.optional($.commaSep1($, $.expression)),
      ')',
    ),

    _primary_expression: $ => $.choice(
      $.integer_literal,
      $.float_literal,
      $.string_literal,
      $.boolean_literal,
      $.unit_literal,
      $.identifier,
      $.parenthesized_expression,
    ),

    parenthesized_expression: $ => $.seq(
      '(',
      $.expression,
      ')',
    ),

    integer_literal: $ => $.token($.seq(
      $.optional('-'),
      /\d+/,
    )),

    float_literal: $ => $.token($.seq(
      $.optional('-'),
      $.choice(
        $.seq(/\d+/, '.', /\d*/),
        $.seq('.', /\d+/),
      ),
    )),

    string_literal: $ => $.seq(
      '"',
      $.repeat($.choice($.string_content, $.escape_sequence)),
      '"',
    ),

    escape_sequence: $ => $.token($.seq(
      '\\',
      $.choice('n', 'r', 't', '\\', '"', "'", '0', '{', '}'),
    )),

    boolean_literal: $ => $.choice('true', 'false'),

    unit_literal: $ => '()',

    identifier: $ => $.token($.seq(
      $.choice(/[a-zA-Z_]/, /[\p{L}\p{Nl}]/),
      $.repeat($.choice(/[a-zA-Z0-9_]/, /[\p{L}\p{Nl}\p{Mn}\p{Mc}\p{Pc}\p{Cf}]/)),
    )),

    block_comment: $ => $.token($.seq(
      '/*',
      $.repeat($.choice(
        $.block_comment,
        /[^*/]/,
      )),
      '*/',
    )),

    line_comment: $ => $.token($.seq(
      '//',
      /[^\n]*/,
    )),
  },
});
