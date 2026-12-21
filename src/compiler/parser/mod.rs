mod expressions;
mod statements;

use crate::compiler::ast::{FunctionDecl, Item, Parameter, Program};
use crate::compiler::lexer::{Token, TokenKind};
use crate::diagnostics::{Diagnostic, SourceFile, Span};

pub struct Parser<'a> {
    pub(super) source: &'a SourceFile,
    pub(super) tokens: Vec<Token>,
    pub(super) current: usize,
}

impl<'a> Parser<'a> {
    pub fn new(source: &'a SourceFile, tokens: Vec<Token>) -> Self {
        Self {
            source,
            tokens,
            current: 0,
        }
    }

    pub fn parse_program(
        source: &'a SourceFile,
        tokens: Vec<Token>,
    ) -> Result<Program, Diagnostic> {
        let mut parser = Self::new(source, tokens);
        parser.parse()
    }

    pub(super) fn parse(&mut self) -> Result<Program, Diagnostic> {
        let mut items = Vec::new();
        while !self.is_at_end() {
            if self.consume(&TokenKind::Semicolon) {
                continue;
            }
            match self.peek_kind() {
                TokenKind::Fn => items.push(Item::Function(self.parse_function()?)),
                TokenKind::RightBrace => {
                    return Err(
                        self.error_here("unexpected `}`", "there is no block to close here")
                    );
                }
                TokenKind::Else => {
                    return Err(self.error_here(
                        "`else` without a matching `if`",
                        "move `else` directly after an `if` block",
                    ));
                }
                _ => items.push(Item::Statement(self.parse_statement()?)),
            }
        }
        Ok(Program::new(items))
    }

    fn parse_function(&mut self) -> Result<FunctionDecl, Diagnostic> {
        let fn_token = self.advance();
        let (name, name_span) = self.expect_identifier(
            "expected a function name after `fn`",
            "function name expected",
        )?;
        self.expect(
            &TokenKind::LeftParen,
            "expected `(` after the function name",
            "function parameter list starts with `(`",
        )?;
        let mut params = Vec::new();
        if !self.check(&TokenKind::RightParen) {
            loop {
                let (param_name, param_span) =
                    self.expect_identifier("expected a parameter name", "parameter name expected")?;
                params.push(Parameter {
                    name: param_name,
                    span: param_span,
                });
                if !self.consume(&TokenKind::Comma) {
                    break;
                }
                if self.check(&TokenKind::RightParen) {
                    break;
                }
            }
        }
        self.expect(
            &TokenKind::RightParen,
            "expected `)` after function parameters",
            "parameter list is missing `)`",
        )?;
        let body = self.parse_block()?;
        let span = fn_token.span.join(body.span);
        Ok(FunctionDecl {
            name,
            name_span,
            params,
            body,
            span,
        })
    }

    pub(super) fn peek(&self) -> &Token {
        &self.tokens[self.current]
    }

    pub(super) fn peek_kind(&self) -> &TokenKind {
        &self.peek().kind
    }

    pub(super) fn peek_span(&self) -> Span {
        self.peek().span
    }

    pub(super) fn previous(&self) -> &Token {
        &self.tokens[self.current.saturating_sub(1)]
    }

    pub(super) fn is_at_end(&self) -> bool {
        matches!(self.peek_kind(), TokenKind::Eof)
    }

    pub(super) fn check(&self, kind: &TokenKind) -> bool {
        self.peek_kind() == kind
    }

    pub(super) fn advance(&mut self) -> Token {
        let token = self.peek().clone();
        if !self.is_at_end() {
            self.current += 1;
        }
        token
    }

    pub(super) fn consume(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    pub(super) fn expect(
        &mut self,
        kind: &TokenKind,
        message: &str,
        label: &str,
    ) -> Result<Token, Diagnostic> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            Err(self.error_here(
                format!("{message}, found {}", self.peek_kind().describe()),
                label,
            ))
        }
    }

    pub(super) fn expect_identifier(
        &mut self,
        message: &str,
        label: &str,
    ) -> Result<(String, Span), Diagnostic> {
        if let TokenKind::Identifier(name) = self.peek_kind().clone() {
            let token = self.advance();
            Ok((name, token.span))
        } else {
            Err(self.error_here(
                format!("{message}, found {}", self.peek_kind().describe()),
                label,
            ))
        }
    }

    pub(super) fn error_here(&self, message: impl Into<String>, label: &str) -> Diagnostic {
        self.error_at(self.peek_span(), message, label)
    }

    pub(super) fn error_at(
        &self,
        span: Span,
        message: impl Into<String>,
        label: &str,
    ) -> Diagnostic {
        Diagnostic::new(message, span).with_label(label)
    }

    pub(super) fn line_of(&self, span: Span) -> usize {
        self.source.line_col(span.start).line
    }
}
