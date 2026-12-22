use crate::diagnostics::{Diagnostic, SourceFile, Span};

use super::token::{Token, TokenKind};

pub struct Lexer<'a> {
    text: &'a str,
    position: usize,
    tokens: Vec<Token>,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a SourceFile) -> Self {
        Self {
            text: source.text(),
            position: 0,
            tokens: Vec::new(),
            diagnostics: Vec::new(),
        }
    }

    pub fn tokenize(mut self) -> (Vec<Token>, Vec<Diagnostic>) {
        while !self.is_at_end() {
            self.skip_trivia();
            if self.is_at_end() {
                break;
            }
            let start = self.position;
            let Some(ch) = self.peek_char() else {
                break;
            };
            match ch {
                '"' => self.lex_string(),
                ch if ch.is_ascii_digit() => self.lex_number(),
                ch if is_identifier_start(ch) => self.lex_identifier(),
                _ => self.lex_symbol(),
            }
            if self.position == start {
                self.advance_char();
            }
        }
        self.tokens.push(Token::new(
            TokenKind::Eof,
            Span::new(self.text.len(), self.text.len()),
        ));
        (self.tokens, self.diagnostics)
    }

    fn skip_trivia(&mut self) {
        loop {
            while let Some(ch) = self.peek_char() {
                if ch.is_whitespace() {
                    self.advance_char();
                } else {
                    break;
                }
            }
            if self.starts_with("//") {
                while let Some(ch) = self.peek_char() {
                    self.advance_char();
                    if ch == '\n' {
                        break;
                    }
                }
                continue;
            }
            if self.starts_with("/*") {
                self.skip_block_comment();
                continue;
            }
            break;
        }
    }

    fn skip_block_comment(&mut self) {
        let start = self.position;
        self.advance_bytes(2);
        while !self.is_at_end() {
            if self.starts_with("*/") {
                self.advance_bytes(2);
                return;
            }
            self.advance_char();
        }
        self.diagnostics.push(
            Diagnostic::new(
                "unterminated block comment",
                Span::new(start, self.text.len()),
            )
            .with_label("comment starts here")
            .with_help("close the comment with `*/`"),
        );
    }

    fn lex_string(&mut self) {
        let start = self.position;
        self.advance_bytes(1);
        let mut value = String::new();
        while let Some(ch) = self.peek_char() {
            if ch == '"' {
                self.advance_bytes(1);
                self.tokens.push(Token::new(
                    TokenKind::String(value),
                    Span::new(start, self.position),
                ));
                return;
            }
            if ch == '\n' {
                break;
            }
            if ch == '\\' {
                let escape_start = self.position;
                self.advance_bytes(1);
                let Some(escaped) = self.peek_char() else {
                    break;
                };
                self.advance_char();
                match escaped {
                    'n' => value.push('\n'),
                    'r' => value.push('\r'),
                    't' => value.push('\t'),
                    '\\' => value.push('\\'),
                    '"' => value.push('"'),
                    '\'' => value.push('\''),
                    '{' => value.push('{'),
                    '}' => value.push('}'),
                    '0' => value.push('\0'),
                    'u' => self.lex_unicode_escape(&mut value, escape_start),
                    other => {
                        self.diagnostics.push(
                            Diagnostic::new(
                                format!("unknown escape sequence `\\{other}`"),
                                Span::new(escape_start, self.position),
                            )
                            .with_label("invalid escape")
                            .with_help("use `\\n`, `\\t`, `\\r`, `\\\\`, `\\\"`, `\\{` or `\\}`"),
                        );
                        value.push(other);
                    }
                }
                continue;
            }
            value.push(ch);
            self.advance_char();
        }
        self.diagnostics.push(
            Diagnostic::new(
                "unterminated string literal",
                Span::new(start, self.position),
            )
            .with_label("string starts here")
            .with_help("add a closing `\"` before the end of the line"),
        );
        self.tokens.push(Token::new(
            TokenKind::String(value),
            Span::new(start, self.position),
        ));
    }

    fn lex_number(&mut self) {
        let start = self.position;
        while self.peek_char().is_some_and(|ch| ch.is_ascii_digit()) {
            self.advance_char();
        }
        let mut is_float = false;
        if self.peek_char() == Some('.')
            && self.peek_char_at(1).is_some_and(|ch| ch.is_ascii_digit())
        {
            is_float = true;
            self.advance_bytes(1);
            while self.peek_char().is_some_and(|ch| ch.is_ascii_digit()) {
                self.advance_char();
            }
        }
        let text = &self.text[start..self.position];
        let span = Span::new(start, self.position);
        if is_float {
            match text.parse::<f64>() {
                Ok(value) if value.is_finite() => {
                    self.tokens.push(Token::new(TokenKind::Float(value), span))
                }
                _ => self.number_error(
                    "floating-point literal is out of range",
                    span,
                    "use a finite number between the supported floating-point limits",
                    TokenKind::Float(0.0),
                ),
            }
        } else {
            match text.parse::<i64>() {
                Ok(value) => self
                    .tokens
                    .push(Token::new(TokenKind::Integer(value), span)),
                Err(_) => self.number_error(
                    "integer literal is too large for a 64-bit integer",
                    span,
                    format!("maximum integer value is {}", i64::MAX),
                    TokenKind::Integer(0),
                ),
            }
        }
    }

    fn number_error(
        &mut self,
        message: &str,
        span: Span,
        help: impl Into<String>,
        token: TokenKind,
    ) {
        self.diagnostics.push(
            Diagnostic::new(message, span)
                .with_label("invalid number")
                .with_help(help),
        );
        self.tokens.push(Token::new(token, span));
    }

    fn lex_identifier(&mut self) {
        let start = self.position;
        self.advance_char();
        while self.peek_char().is_some_and(is_identifier_continue) {
            self.advance_char();
        }
        let text = &self.text[start..self.position];
        let kind = match text {
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "mut" => TokenKind::Mut,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            "try" => TokenKind::Try,
            "catch" => TokenKind::Catch,
            "use" => TokenKind::Use,
            "return" => TokenKind::Return,
            "break" => TokenKind::Break,
            "continue" => TokenKind::Continue,
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            _ => TokenKind::Identifier(text.to_string()),
        };
        self.tokens
            .push(Token::new(kind, Span::new(start, self.position)));
    }

    fn lex_symbol(&mut self) {
        let start = self.position;
        let ch = self.advance_char().unwrap_or('\0');
        let next = self.peek_char();
        let kind = match (ch, next) {
            ('+', Some('=')) => Some((TokenKind::PlusAssign, 2)),
            ('-', Some('=')) => Some((TokenKind::MinusAssign, 2)),
            ('*', Some('=')) => Some((TokenKind::StarAssign, 2)),
            ('/', Some('=')) => Some((TokenKind::SlashAssign, 2)),
            ('%', Some('=')) => Some((TokenKind::PercentAssign, 2)),
            ('=', Some('=')) => Some((TokenKind::EqualEqual, 2)),
            ('!', Some('=')) => Some((TokenKind::BangEqual, 2)),
            ('<', Some('=')) => Some((TokenKind::LessEqual, 2)),
            ('>', Some('=')) => Some((TokenKind::GreaterEqual, 2)),
            ('&', Some('&')) => Some((TokenKind::AndAnd, 2)),
            ('|', Some('|')) => Some((TokenKind::OrOr, 2)),
            ('+', _) => Some((TokenKind::Plus, 1)),
            ('-', _) => Some((TokenKind::Minus, 1)),
            ('*', _) => Some((TokenKind::Star, 1)),
            ('/', _) => Some((TokenKind::Slash, 1)),
            ('%', _) => Some((TokenKind::Percent, 1)),
            ('=', _) => Some((TokenKind::Assign, 1)),
            ('<', _) => Some((TokenKind::Less, 1)),
            ('>', _) => Some((TokenKind::Greater, 1)),
            ('!', _) => Some((TokenKind::Bang, 1)),
            ('(', _) => Some((TokenKind::LeftParen, 1)),
            (')', _) => Some((TokenKind::RightParen, 1)),
            ('[', _) => Some((TokenKind::LeftBracket, 1)),
            (']', _) => Some((TokenKind::RightBracket, 1)),
            ('{', _) => Some((TokenKind::LeftBrace, 1)),
            ('}', _) => Some((TokenKind::RightBrace, 1)),
            (',', _) => Some((TokenKind::Comma, 1)),
            (':', _) => Some((TokenKind::Colon, 1)),
            (';', _) => Some((TokenKind::Semicolon, 1)),
            _ => None,
        };
        if let Some((kind, width)) = kind {
            if width == 2 {
                self.advance_char();
            }
            self.tokens
                .push(Token::new(kind, Span::new(start, self.position)));
            return;
        }
        let help = match ch {
            '&' => "use `&&` for logical and",
            '|' => "use `||` for logical or",
            _ => "remove it or replace it with a valid Milsi token",
        };
        self.diagnostics.push(
            Diagnostic::new(
                format!("unexpected character `{ch}`"),
                Span::new(start, self.position),
            )
            .with_label("not valid in Milsi source")
            .with_help(help),
        );
    }

    fn lex_unicode_escape(&mut self, value: &mut String, escape_start: usize) {
        let Some('{') = self.peek_char() else {
            self.diagnostics.push(
                Diagnostic::new(
                    "invalid unicode escape sequence",
                    Span::new(escape_start, self.position),
                )
                .with_label("expected `{` after `\\u`")
                .with_help("use `\\u{XXXX}` where XXXX is a hexadecimal code point"),
            );
            return;
        };
        self.advance_char();

        let mut hex = String::new();
        while let Some(ch) = self.peek_char() {
            if ch == '}' {
                break;
            }
            if ch.is_ascii_hexdigit() {
                hex.push(ch);
                self.advance_char();
            } else {
                break;
            }
        }

        if self.peek_char() != Some('}') {
            self.diagnostics.push(
                Diagnostic::new(
                    "invalid unicode escape sequence",
                    Span::new(escape_start, self.position),
                )
                .with_label("unterminated unicode escape")
                .with_help("close the escape with `}`"),
            );
            return;
        }
        self.advance_char();

        if hex.is_empty() {
            self.diagnostics.push(
                Diagnostic::new(
                    "invalid unicode escape sequence",
                    Span::new(escape_start, self.position),
                )
                .with_label("empty unicode escape")
                .with_help("use `\\u{XXXX}` with at least one hexadecimal digit"),
            );
            return;
        }

        match u32::from_str_radix(&hex, 16) {
            Ok(code_point) => match char::from_u32(code_point) {
                Some(ch) => value.push(ch),
                None => {
                    self.diagnostics.push(
                        Diagnostic::new(
                            "invalid unicode escape sequence",
                            Span::new(escape_start, self.position),
                        )
                        .with_label("invalid unicode code point")
                        .with_help("use a valid unicode scalar value"),
                    );
                }
            },
            Err(_) => {
                self.diagnostics.push(
                    Diagnostic::new(
                        "invalid unicode escape sequence",
                        Span::new(escape_start, self.position),
                    )
                    .with_label("invalid hexadecimal digits")
                    .with_help("use hexadecimal digits `0-9`, `a-f`, or `A-F`"),
                );
            }
        }
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.text.len()
    }

    fn starts_with(&self, pattern: &str) -> bool {
        self.text[self.position..].starts_with(pattern)
    }

    fn peek_char(&self) -> Option<char> {
        self.text[self.position..].chars().next()
    }

    fn peek_char_at(&self, offset: usize) -> Option<char> {
        self.text[self.position..].chars().nth(offset)
    }

    fn advance_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.position += ch.len_utf8();
        Some(ch)
    }

    fn advance_bytes(&mut self, count: usize) {
        self.position = (self.position + count).min(self.text.len());
    }
}

fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_alphabetic()
}

fn is_identifier_continue(ch: char) -> bool {
    ch == '_' || ch.is_alphanumeric()
}
