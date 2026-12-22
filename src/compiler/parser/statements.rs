use crate::compiler::ast::{Block, ElseBranch, Stmt, StmtKind};
use crate::compiler::lexer::TokenKind;
use crate::diagnostics::{Diagnostic, Span};

use super::Parser;

impl Parser<'_> {
    pub(super) fn parse_statement(&mut self) -> Result<Stmt, Diagnostic> {
        match self.peek_kind() {
            TokenKind::Let => self.parse_let(),
            TokenKind::If => self.parse_if(),
            TokenKind::While => self.parse_while(),
            TokenKind::For => self.parse_for(),
            TokenKind::Try => self.parse_try(),
            TokenKind::Return => self.parse_return(),
            TokenKind::Break => self.parse_break_or_continue(true),
            TokenKind::Continue => self.parse_break_or_continue(false),
            TokenKind::LeftBrace => {
                let block = self.parse_block()?;
                let span = block.span;
                Ok(Stmt::new(StmtKind::Block(block), span))
            }
            TokenKind::Fn => Err(self
                .error_here(
                    "functions can only be declared at the top level",
                    "nested function declaration",
                )
                .with_help("move this `fn` declaration outside the current block")),
            TokenKind::Else => Err(self.error_here(
                "`else` without a matching `if`",
                "move `else` directly after an `if` block",
            )),
            TokenKind::Use => Err(self
                .error_here(
                    "`use` cannot be resolved here",
                    "the imported file was not found",
                )
                .with_help("put `use \"path.mls\"` on its own line at the top of the file")),
            TokenKind::Catch => Err(self.error_here(
                "`catch` without a matching `try`",
                "move `catch` directly after a `try` block",
            )),
            _ => self.parse_expression_statement(),
        }
    }

    pub(super) fn parse_block(&mut self) -> Result<Block, Diagnostic> {
        let open = self.expect(
            &TokenKind::LeftBrace,
            "expected `{` to start a block",
            "block opens with `{`",
        )?;
        let mut statements = Vec::new();
        loop {
            if self.check(&TokenKind::RightBrace) {
                break;
            }
            if self.is_at_end() {
                return Err(
                    Diagnostic::new("expected `}` to close this block", open.span)
                        .with_label("block opened here")
                        .with_help("add `}` before the end of the file"),
                );
            }
            if self.consume(&TokenKind::Semicolon) {
                continue;
            }
            statements.push(self.parse_statement()?);
        }
        let close = self.advance();
        Ok(Block::new(statements, open.span.join(close.span)))
    }

    fn parse_let(&mut self) -> Result<Stmt, Diagnostic> {
        let let_token = self.advance();
        let mutable = self.consume(&TokenKind::Mut);
        let (name, name_span) = self.expect_identifier(
            "expected a variable name after `let`",
            "variable name expected",
        )?;
        if !self.consume(&TokenKind::Assign) {
            return Err(self
                .error_here(
                    format!(
                        "expected `=` after variable name, found {}",
                        self.peek_kind().describe()
                    ),
                    "add an initializer, for example `let name = value`",
                )
                .with_help("every Milsi variable must be initialized when it is declared"));
        }
        let initializer = self.parse_expression()?;
        let mut end = initializer.span.end;
        if let Some(semi) = self.consume_semicolon() {
            end = semi.end;
        }
        Ok(Stmt::new(
            StmtKind::Let {
                name,
                name_span,
                mutable,
                initializer,
            },
            Span::new(let_token.span.start, end),
        ))
    }

    fn parse_if(&mut self) -> Result<Stmt, Diagnostic> {
        let if_token = self.advance();
        let condition = self.parse_expression()?;
        let then_branch = self.parse_block()?;
        let mut end = then_branch.span.end;
        let else_branch = if self.consume(&TokenKind::Else) {
            if self.check(&TokenKind::If) {
                let nested = self.parse_if()?;
                end = nested.span.end;
                Some(ElseBranch::If(Box::new(nested)))
            } else {
                let block = self.parse_block()?;
                end = block.span.end;
                Some(ElseBranch::Block(block))
            }
        } else {
            None
        };
        Ok(Stmt::new(
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            },
            Span::new(if_token.span.start, end),
        ))
    }

    fn parse_while(&mut self) -> Result<Stmt, Diagnostic> {
        let while_token = self.advance();
        let condition = self.parse_expression()?;
        let body = self.parse_block()?;
        let span = while_token.span.join(body.span);
        Ok(Stmt::new(StmtKind::While { condition, body }, span))
    }

    fn parse_for(&mut self) -> Result<Stmt, Diagnostic> {
        let for_token = self.advance();
        let (name, name_span) = self.expect_identifier(
            "expected a variable name after `for`",
            "loop variable expected",
        )?;
        self.expect(
            &TokenKind::In,
            "expected `in` after the loop variable",
            "for loops read `for name in items`",
        )?;
        let iterable = self.parse_expression()?;
        let body = self.parse_block()?;
        let span = for_token.span.join(body.span);
        Ok(Stmt::new(
            StmtKind::For {
                name,
                name_span,
                iterable,
                body,
            },
            span,
        ))
    }

    fn parse_try(&mut self) -> Result<Stmt, Diagnostic> {
        let try_token = self.advance();
        let body = self.parse_block()?;
        self.expect(
            &TokenKind::Catch,
            "expected `catch` after the `try` block",
            "add `catch name { ... }` to handle the error",
        )?;
        let (error_name, error_span) = self.expect_identifier(
            "expected a variable name after `catch`",
            "error variable expected",
        )?;
        let catch_body = self.parse_block()?;
        let span = try_token.span.join(catch_body.span);
        Ok(Stmt::new(
            StmtKind::Try {
                body,
                error_name,
                error_span,
                catch_body,
            },
            span,
        ))
    }

    fn parse_return(&mut self) -> Result<Stmt, Diagnostic> {
        let return_token = self.advance();
        let next_starts_expression = can_start_expression(self.peek_kind());
        let next_is_later = self.line_of(self.peek_span()) > self.line_of(return_token.span);
        let value = if self.check(&TokenKind::Semicolon)
            || self.check(&TokenKind::RightBrace)
            || self.is_at_end()
            || !next_starts_expression
            || next_is_later
        {
            None
        } else {
            Some(self.parse_expression()?)
        };
        let mut end = self.previous().span.end;
        if let Some(semi) = self.consume_semicolon() {
            end = semi.end;
        }
        Ok(Stmt::new(
            StmtKind::Return { value },
            Span::new(return_token.span.start, end),
        ))
    }

    fn parse_break_or_continue(&mut self, is_break: bool) -> Result<Stmt, Diagnostic> {
        let token = self.advance();
        let mut end = token.span.end;
        if let Some(semi) = self.consume_semicolon() {
            end = semi.end;
        }
        let kind = if is_break {
            StmtKind::Break
        } else {
            StmtKind::Continue
        };
        Ok(Stmt::new(kind, Span::new(token.span.start, end)))
    }

    fn parse_expression_statement(&mut self) -> Result<Stmt, Diagnostic> {
        let expr = self.parse_expression()?;
        let mut end = expr.span.end;
        if let Some(semi) = self.consume_semicolon() {
            end = semi.end;
        }
        let span = Span::new(expr.span.start, end);
        Ok(Stmt::new(StmtKind::Expression(expr), span))
    }

    fn consume_semicolon(&mut self) -> Option<Span> {
        if self.check(&TokenKind::Semicolon) {
            Some(self.advance().span)
        } else {
            None
        }
    }
}

fn can_start_expression(kind: &TokenKind) -> bool {
    matches!(
        kind,
        TokenKind::Integer(_)
            | TokenKind::Float(_)
            | TokenKind::String(_)
            | TokenKind::True
            | TokenKind::False
            | TokenKind::Identifier(_)
            | TokenKind::LeftParen
            | TokenKind::LeftBracket
            | TokenKind::Minus
            | TokenKind::Bang
    )
}
