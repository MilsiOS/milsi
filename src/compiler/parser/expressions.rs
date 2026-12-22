use crate::compiler::ast::{AssignOperator, BinaryOperator, Expr, ExprKind, UnaryOperator};
use crate::compiler::lexer::TokenKind;
use crate::diagnostics::Diagnostic;

use super::Parser;

impl Parser<'_> {
    pub(super) fn parse_expression(&mut self) -> Result<Expr, Diagnostic> {
        self.parse_assignment()
    }

    fn parse_assignment(&mut self) -> Result<Expr, Diagnostic> {
        let target = self.parse_or()?;
        let operator = match self.peek_kind() {
            TokenKind::Assign => AssignOperator::Assign,
            TokenKind::PlusAssign => AssignOperator::Add,
            TokenKind::MinusAssign => AssignOperator::Subtract,
            TokenKind::StarAssign => AssignOperator::Multiply,
            TokenKind::SlashAssign => AssignOperator::Divide,
            TokenKind::PercentAssign => AssignOperator::Remainder,
            _ => return Ok(target),
        };
        self.advance();
        let value = self.parse_assignment()?;
        let span = target.span.join(value.span);
        match target.kind {
            ExprKind::Variable(name) => Ok(Expr::new(
                ExprKind::Assign {
                    name,
                    name_span: target.span,
                    operator,
                    value: Box::new(value),
                },
                span,
            )),
            ExprKind::Index { object, index } => {
                let ExprKind::Variable(name) = object.kind else {
                    return Err(Diagnostic::new("invalid assignment target", target.span)
                        .with_label("only an element of a variable can be assigned")
                        .with_help("store the collection in a variable first"));
                };
                Ok(Expr::new(
                    ExprKind::IndexAssign {
                        name,
                        name_span: object.span,
                        index,
                        operator,
                        value: Box::new(value),
                    },
                    span,
                ))
            }
            _ => Err(Diagnostic::new("invalid assignment target", target.span)
                .with_label("only a variable or an element can be assigned")
                .with_help(
                    "assign to a name or an element, for example `count = 1` or `items[0] = 1`",
                )),
        }
    }

    fn parse_or(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_and()?;
        while self.consume(&TokenKind::OrOr) {
            let right = self.parse_and()?;
            left = binary(left, BinaryOperator::Or, right);
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_equality()?;
        while self.consume(&TokenKind::AndAnd) {
            let right = self.parse_equality()?;
            left = binary(left, BinaryOperator::And, right);
        }
        Ok(left)
    }

    fn parse_equality(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_comparison()?;
        loop {
            let operator = match self.peek_kind() {
                TokenKind::EqualEqual => BinaryOperator::Equal,
                TokenKind::BangEqual => BinaryOperator::NotEqual,
                _ => break,
            };
            self.advance();
            let right = self.parse_comparison()?;
            left = binary(left, operator, right);
        }
        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_term()?;
        loop {
            let operator = match self.peek_kind() {
                TokenKind::Less => BinaryOperator::Less,
                TokenKind::LessEqual => BinaryOperator::LessEqual,
                TokenKind::Greater => BinaryOperator::Greater,
                TokenKind::GreaterEqual => BinaryOperator::GreaterEqual,
                _ => break,
            };
            self.advance();
            let right = self.parse_term()?;
            left = binary(left, operator, right);
        }
        Ok(left)
    }

    fn parse_term(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_factor()?;
        loop {
            let operator = match self.peek_kind() {
                TokenKind::Plus => BinaryOperator::Add,
                TokenKind::Minus => BinaryOperator::Subtract,
                _ => break,
            };
            self.advance();
            let right = self.parse_factor()?;
            left = binary(left, operator, right);
        }
        Ok(left)
    }

    fn parse_factor(&mut self) -> Result<Expr, Diagnostic> {
        let mut left = self.parse_unary()?;
        loop {
            let operator = match self.peek_kind() {
                TokenKind::Star => BinaryOperator::Multiply,
                TokenKind::Slash => BinaryOperator::Divide,
                TokenKind::Percent => BinaryOperator::Remainder,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary()?;
            left = binary(left, operator, right);
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, Diagnostic> {
        let operator = match self.peek_kind() {
            TokenKind::Minus => Some(UnaryOperator::Negate),
            TokenKind::Bang => Some(UnaryOperator::Not),
            _ => None,
        };
        if let Some(operator) = operator {
            let token = self.advance();
            let operand = self.parse_unary()?;
            let span = token.span.join(operand.span);
            return Ok(Expr::new(
                ExprKind::Unary {
                    operator,
                    operand: Box::new(operand),
                },
                span,
            ));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, Diagnostic> {
        let mut expression = self.parse_atom()?;
        while self.check(&TokenKind::LeftBracket) {
            self.advance();
            let index = self.parse_expression()?;
            let close = self.expect(
                &TokenKind::RightBracket,
                "expected `]` after index",
                "index expression is missing `]`",
            )?;
            let span = expression.span.join(close.span);
            expression = Expr::new(
                ExprKind::Index {
                    object: Box::new(expression),
                    index: Box::new(index),
                },
                span,
            );
        }
        Ok(expression)
    }

    fn parse_atom(&mut self) -> Result<Expr, Diagnostic> {
        let token = self.advance();
        let span = token.span;
        match token.kind {
            TokenKind::Integer(value) => Ok(Expr::new(ExprKind::Integer(value), span)),
            TokenKind::Float(value) => Ok(Expr::new(ExprKind::Float(value), span)),
            TokenKind::String(value) => Ok(Expr::new(ExprKind::String(value), span)),
            TokenKind::True => Ok(Expr::new(ExprKind::Bool(true), span)),
            TokenKind::False => Ok(Expr::new(ExprKind::Bool(false), span)),
            TokenKind::Identifier(name) => self.parse_identifier(name, span),
            TokenKind::LeftBracket => {
                let mut items = Vec::new();
                if !self.check(&TokenKind::RightBracket) {
                    loop {
                        items.push(self.parse_expression()?);
                        if !self.consume(&TokenKind::Comma) {
                            break;
                        }
                        if self.check(&TokenKind::RightBracket) {
                            break;
                        }
                    }
                }
                let close = self.expect(
                    &TokenKind::RightBracket,
                    "expected `]` after array elements",
                    "array literal is missing `]`",
                )?;
                Ok(Expr::new(ExprKind::Array(items), span.join(close.span)))
            }
            TokenKind::LeftBrace => {
                let mut entries = Vec::new();
                if !self.check(&TokenKind::RightBrace) {
                    loop {
                        let key_span = self.peek_span();
                        let key = match self.peek_kind().clone() {
                            TokenKind::String(key) => key,
                            other => {
                                return Err(Diagnostic::new(
                                    format!(
                                        "expected a string key in a map literal, found {}",
                                        other.describe()
                                    ),
                                    key_span,
                                )
                                .with_label("map keys are strings")
                                .with_help(
                                    "write the key as a string, for example `{\"name\": 1}`",
                                ));
                            }
                        };
                        self.advance();
                        self.expect(
                            &TokenKind::Colon,
                            "expected `:` after the map key",
                            "add `: value` after the key",
                        )?;
                        let item = self.parse_expression()?;
                        entries.push((key, item));
                        if !self.consume(&TokenKind::Comma) {
                            break;
                        }
                        if self.check(&TokenKind::RightBrace) {
                            break;
                        }
                    }
                }
                let close = self.expect(
                    &TokenKind::RightBrace,
                    "expected `}` after map entries",
                    "map literal is missing `}`",
                )?;
                Ok(Expr::new(ExprKind::Map(entries), span.join(close.span)))
            }
            TokenKind::LeftParen => {
                let inner = self.parse_expression()?;
                let close = self.expect(
                    &TokenKind::RightParen,
                    "expected `)` after expression",
                    "grouped expression is missing `)`",
                )?;
                Ok(Expr::new(inner.kind, span.join(close.span)))
            }
            other => Err(Diagnostic::new(
                format!("expected an expression, found {}", other.describe()),
                span,
            )
            .with_label("expression expected here")
            .with_help("provide a value, a variable, or a function call")),
        }
    }

    fn parse_identifier(
        &mut self,
        name: String,
        span: crate::diagnostics::Span,
    ) -> Result<Expr, Diagnostic> {
        if !self.consume(&TokenKind::LeftParen) {
            return Ok(Expr::new(ExprKind::Variable(name), span));
        }
        let mut arguments = Vec::new();
        if !self.check(&TokenKind::RightParen) {
            loop {
                arguments.push(self.parse_expression()?);
                if !self.consume(&TokenKind::Comma) {
                    break;
                }
                if self.check(&TokenKind::RightParen) {
                    break;
                }
            }
        }
        let close = self.expect(
            &TokenKind::RightParen,
            "expected `)` after function arguments",
            "function call is missing `)`",
        )?;
        Ok(Expr::new(
            ExprKind::Call {
                callee: name,
                arguments,
            },
            span.join(close.span),
        ))
    }
}

fn binary(left: Expr, operator: BinaryOperator, right: Expr) -> Expr {
    let span = left.span.join(right.span);
    Expr::new(
        ExprKind::Binary {
            left: Box::new(left),
            operator,
            right: Box::new(right),
        },
        span,
    )
}
