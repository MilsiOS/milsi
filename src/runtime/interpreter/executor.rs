use std::io::{self, BufRead, Write};

use crate::compiler::ast::{Block, ElseBranch, Expr, FunctionDecl, Program, Stmt, StmtKind};
use crate::diagnostics::{Diagnostic, Span};
use crate::runtime::functions::FunctionRegistry;
use crate::runtime::values::Value;
use crate::runtime::variables::{Environment, GlobalScope};
use crate::standard::print as print_builtin;

use super::Flow;

pub const MAX_CALL_DEPTH: usize = 64;

pub struct Interpreter<'a, 'o> {
    pub(super) functions: FunctionRegistry<'a>,
    global: GlobalScope,
    output: &'o mut dyn Write,
    input: Box<dyn BufRead>,
    call_depth: usize,
}

impl<'a, 'o> Interpreter<'a, 'o> {
    pub fn execute(program: &'a Program, output: &'o mut dyn Write) -> Result<(), Diagnostic> {
        Self::execute_with_input(program, output, Box::new(io::stdin().lock()))
    }

    pub fn execute_with_input(
        program: &'a Program,
        output: &'o mut dyn Write,
        input: Box<dyn BufRead>,
    ) -> Result<(), Diagnostic> {
        let environment = Environment::new();
        let global = environment.global();
        let mut interpreter = Self {
            functions: FunctionRegistry::new(program),
            global,
            output,
            input,
            call_depth: 0,
        };
        interpreter.run(program, environment)
    }

    fn run(
        &mut self,
        program: &'a Program,
        mut environment: Environment,
    ) -> Result<(), Diagnostic> {
        for statement in program.top_level_statements() {
            match self.execute_statement(statement, &mut environment)? {
                Flow::Normal => {}
                Flow::Return(_) => {
                    return Err(Diagnostic::new(
                        "`return` can only be used inside a function",
                        statement.span,
                    )
                    .with_label("not inside a function"));
                }
                Flow::Break(span) => return Err(break_outside_loop(span)),
                Flow::Continue(span) => return Err(continue_outside_loop(span)),
            }
        }
        if let Some(main) = self.functions.get("main") {
            if !main.params.is_empty() {
                return Err(Diagnostic::new(
                    "entry function `main` cannot take parameters",
                    main.name_span,
                )
                .with_label("`main` is called automatically without arguments"));
            }
            self.call_function(main, Vec::new(), main.name_span)?;
        }
        Ok(())
    }

    pub(super) fn execute_statements(
        &mut self,
        statements: &[Stmt],
        environment: &mut Environment,
    ) -> Result<Flow, Diagnostic> {
        for statement in statements {
            match self.execute_statement(statement, environment)? {
                Flow::Normal => {}
                other => return Ok(other),
            }
        }
        Ok(Flow::Normal)
    }

    pub(super) fn execute_statement(
        &mut self,
        statement: &Stmt,
        environment: &mut Environment,
    ) -> Result<Flow, Diagnostic> {
        match &statement.kind {
            StmtKind::Let {
                name,
                mutable,
                initializer,
                ..
            } => {
                let value = self.evaluate(initializer, environment)?;
                environment.define(name.clone(), value, *mutable);
                Ok(Flow::Normal)
            }
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let value = self.evaluate(condition, environment)?;
                if condition_bool(value, condition.span)? {
                    self.execute_block(then_branch, environment)
                } else if let Some(branch) = else_branch {
                    match branch {
                        ElseBranch::Block(block) => self.execute_block(block, environment),
                        ElseBranch::If(nested) => self.execute_statement(nested, environment),
                    }
                } else {
                    Ok(Flow::Normal)
                }
            }
            StmtKind::While { condition, body } => self.execute_while(condition, body, environment),
            StmtKind::For {
                name,
                iterable,
                body,
                ..
            } => self.execute_for(name, iterable, body, environment),
            StmtKind::Try {
                body,
                error_name,
                catch_body,
                ..
            } => self.execute_try(body, error_name, catch_body, environment),
            StmtKind::Return { value } => {
                let value = match value {
                    Some(expression) => self.evaluate(expression, environment)?,
                    None => Value::Unit,
                };
                Ok(Flow::Return(value))
            }
            StmtKind::Break => Ok(Flow::Break(statement.span)),
            StmtKind::Continue => Ok(Flow::Continue(statement.span)),
            StmtKind::Block(block) => self.execute_block(block, environment),
            StmtKind::Expression(expression) => {
                self.evaluate(expression, environment)?;
                Ok(Flow::Normal)
            }
        }
    }

    fn execute_block(
        &mut self,
        block: &Block,
        environment: &mut Environment,
    ) -> Result<Flow, Diagnostic> {
        environment.push_scope();
        let result = self.execute_statements(&block.statements, environment);
        environment.pop_scope();
        result
    }

    fn execute_while(
        &mut self,
        condition: &Expr,
        body: &Block,
        environment: &mut Environment,
    ) -> Result<Flow, Diagnostic> {
        loop {
            let value = self.evaluate(condition, environment)?;
            if !condition_bool(value, condition.span)? {
                break;
            }
            match self.execute_block(body, environment)? {
                Flow::Normal | Flow::Continue(_) => continue,
                Flow::Break(_) => break,
                Flow::Return(value) => return Ok(Flow::Return(value)),
            }
        }
        Ok(Flow::Normal)
    }

    fn execute_for(
        &mut self,
        name: &str,
        iterable: &Expr,
        body: &Block,
        environment: &mut Environment,
    ) -> Result<Flow, Diagnostic> {
        let value = self.evaluate(iterable, environment)?;
        let items = match value {
            Value::Array(items) => items,
            Value::String(text) => text
                .chars()
                .map(|ch| Value::String(ch.to_string()))
                .collect(),
            other => {
                return Err(Diagnostic::new(
                    format!(
                        "`for` needs an array or a string, found {}",
                        other.type_name()
                    ),
                    iterable.span,
                )
                .with_label("iterable value expected")
                .with_help("use an array such as `[1, 2, 3]`, a string, or `range(0, 10)`"));
            }
        };
        for item in items {
            environment.push_scope();
            environment.define(name.to_string(), item, false);
            let result = self.execute_statements(&body.statements, environment);
            environment.pop_scope();
            match result? {
                Flow::Normal | Flow::Continue(_) => {}
                Flow::Break(_) => break,
                Flow::Return(value) => return Ok(Flow::Return(value)),
            }
        }
        Ok(Flow::Normal)
    }

    fn execute_try(
        &mut self,
        body: &Block,
        error_name: &str,
        catch_body: &Block,
        environment: &mut Environment,
    ) -> Result<Flow, Diagnostic> {
        match self.execute_block(body, environment) {
            Ok(flow) => Ok(flow),
            Err(diagnostic) => {
                let message = match &diagnostic.help {
                    Some(help) => format!("{} ({help})", diagnostic.message),
                    None => diagnostic.message.clone(),
                };
                environment.push_scope();
                environment.define(error_name.to_string(), Value::String(message), false);
                let result = self.execute_block(catch_body, environment);
                environment.pop_scope();
                result
            }
        }
    }

    pub(super) fn call_function(
        &mut self,
        function: &'a FunctionDecl,
        arguments: Vec<Value>,
        call_span: Span,
    ) -> Result<Value, Diagnostic> {
        if arguments.len() != function.params.len() {
            return Err(Diagnostic::new(
                format!(
                    "function `{}` expects {} arguments, but {} were provided",
                    function.name,
                    function.params.len(),
                    arguments.len()
                ),
                call_span,
            )
            .with_label("wrong number of arguments"));
        }
        if self.call_depth >= MAX_CALL_DEPTH {
            return Err(Diagnostic::new(
                format!("maximum call depth of {MAX_CALL_DEPTH} exceeded"),
                call_span,
            )
            .with_label("too many nested function calls")
            .with_help("check for infinite recursion or reduce the recursion depth"));
        }
        let mut local = Environment::child_of(&self.global);
        for (parameter, argument) in function.params.iter().zip(arguments) {
            local.define(parameter.name.clone(), argument, false);
        }
        self.call_depth += 1;
        let result = self.execute_statements(&function.body.statements, &mut local);
        self.call_depth -= 1;
        match result? {
            Flow::Normal => Ok(Value::Unit),
            Flow::Return(value) => Ok(value),
            Flow::Break(span) => Err(break_outside_loop(span)),
            Flow::Continue(span) => Err(continue_outside_loop(span)),
        }
    }

    pub(super) fn write_print(
        &mut self,
        arguments: &[(Value, Span)],
        call_span: Span,
    ) -> Result<(), Diagnostic> {
        print_builtin(arguments, call_span, self.output)
    }

    pub(super) fn read_input(&mut self, prompt: Option<&str>) -> Result<Value, Diagnostic> {
        if let Some(prompt) = prompt {
            write!(self.output, "{prompt}")
                .and_then(|_| self.output.flush())
                .map_err(|error| {
                    Diagnostic::without_span(format!("failed to write the input prompt: {error}"))
                })?;
        }
        let mut line = String::new();
        self.input.read_line(&mut line).map_err(|error| {
            Diagnostic::without_span(format!("failed to read the standard input: {error}"))
        })?;
        while line.ends_with('\n') || line.ends_with('\r') {
            line.pop();
        }
        Ok(Value::String(line))
    }
}

pub(super) fn condition_bool(value: Value, span: Span) -> Result<bool, Diagnostic> {
    match value {
        Value::Bool(flag) => Ok(flag),
        other => Err(Diagnostic::new(
            format!("condition must be a boolean, found {}", other.type_name()),
            span,
        )
        .with_label("boolean condition expected")
        .with_help("use a comparison such as `value > 0`")),
    }
}

fn break_outside_loop(span: Span) -> Diagnostic {
    Diagnostic::new("`break` can only be used inside a loop", span).with_label("not inside a loop")
}

fn continue_outside_loop(span: Span) -> Diagnostic {
    Diagnostic::new("`continue` can only be used inside a loop", span)
        .with_label("not inside a loop")
}
