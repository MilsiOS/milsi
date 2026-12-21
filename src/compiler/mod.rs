pub mod ast;
pub mod lexer;
pub mod parser;
pub mod semantic;

use crate::diagnostics::{Diagnostic, SourceFile};

use self::ast::Program;
use self::lexer::Lexer;
use self::parser::Parser;
use self::semantic::SemanticAnalyzer;

pub fn compile(source: &SourceFile) -> Result<Program, Vec<Diagnostic>> {
    let (tokens, lex_errors) = Lexer::new(source).tokenize();
    if !lex_errors.is_empty() {
        return Err(lex_errors);
    }
    let program = Parser::parse_program(source, tokens).map_err(|diagnostic| vec![diagnostic])?;
    SemanticAnalyzer::analyze(&program)?;
    Ok(program)
}
