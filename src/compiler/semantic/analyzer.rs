use std::collections::HashMap;

use crate::compiler::ast::{
    Block, ElseBranch, Expr, ExprKind, FunctionDecl, Program, Stmt, StmtKind,
};
use crate::diagnostics::{Diagnostic, Span};
use crate::standard::builtins::{check_arity, lookup as lookup_builtin};

use super::scope::{Binding, BindingKind, ScopeStack};

#[derive(Debug, Clone)]
struct FunctionSignature {
    params: Vec<String>,
}

pub struct SemanticAnalyzer {
    scopes: ScopeStack,
    functions: HashMap<String, FunctionSignature>,
    diagnostics: Vec<Diagnostic>,
    loop_depth: usize,
    function_depth: usize,
}

impl SemanticAnalyzer {
    pub fn analyze(program: &Program) -> Result<(), Vec<Diagnostic>> {
        let mut analyzer = Self::new();
        analyzer.run(program);
        if analyzer.diagnostics.is_empty() {
            Ok(())
        } else {
            Err(analyzer.diagnostics)
        }
    }

    fn new() -> Self {
        Self {
            scopes: ScopeStack::new(),
            functions: HashMap::new(),
            diagnostics: Vec::new(),
            loop_depth: 0,
            function_depth: 0,
        }
    }

    fn run(&mut self, program: &Program) {
        self.collect_functions(program);
        for statement in program.top_level_statements() {
            self.analyze_statement(statement);
        }
        for function in program.functions() {
            self.analyze_function(function);
        }
    }

    fn collect_functions(&mut self, program: &Program) {
        for function in program.functions() {
            if let Some(builtin) = lookup_builtin(&function.name) {
                self.diagnostics.push(
                    Diagnostic::new(
                        format!(
                            "`{}` is a builtin function and cannot be redefined",
                            builtin.name
                        ),
                        function.name_span,
                    )
                    .with_label("reserved builtin name")
                    .with_help("rename this function, for example to `print_value`"),
                );
            }
            if function.name == "main" && !function.params.is_empty() {
                self.diagnostics.push(
                    Diagnostic::new(
                        "entry function `main` cannot take parameters",
                        function.name_span,
                    )
                    .with_label("`main` is called automatically without arguments")
                    .with_help("remove the parameters or rename this function"),
                );
            }
            let signature = FunctionSignature {
                params: function
                    .params
                    .iter()
                    .map(|parameter| parameter.name.clone())
                    .collect(),
            };
            if self.functions.contains_key(&function.name) {
                self.diagnostics.push(
                    Diagnostic::new(
                        format!("function `{}` is already defined", function.name),
                        function.name_span,
                    )
                    .with_label("duplicate function definition")
                    .with_help("use a unique function name or remove the duplicate definition"),
                );
            } else {
                self.functions.insert(function.name.clone(), signature);
            }
        }
    }

    fn analyze_function(&mut self, function: &FunctionDecl) {
        self.scopes.push();
        self.loop_depth = 0;
        self.function_depth = 1;
        for parameter in &function.params {
            if self.scopes.lookup_current(&parameter.name).is_some() {
                self.diagnostics.push(
                    Diagnostic::new(
                        format!("duplicate parameter `{}`", parameter.name),
                        parameter.span,
                    )
                    .with_label("parameter name is already used")
                    .with_help("rename one of the parameters"),
                );
                continue;
            }
            self.scopes.define(
                parameter.name.clone(),
                Binding {
                    mutable: false,
                    kind: BindingKind::Parameter,
                },
            );
        }
        self.analyze_statements(&function.body.statements);
        self.scopes.pop();
        self.function_depth = 0;
    }

    fn analyze_block(&mut self, block: &Block) {
        self.scopes.push();
        self.analyze_statements(&block.statements);
        self.scopes.pop();
    }

    fn analyze_statements(&mut self, statements: &[Stmt]) {
        for statement in statements {
            self.analyze_statement(statement);
        }
    }

    fn analyze_statement(&mut self, statement: &Stmt) {
        match &statement.kind {
            StmtKind::Let {
                name,
                name_span: _,
                mutable,
                initializer,
            } => {
                self.analyze_expression(initializer);
                self.scopes.define(
                    name.clone(),
                    Binding {
                        mutable: *mutable,
                        kind: BindingKind::Variable,
                    },
                );
            }
            StmtKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.analyze_expression(condition);
                self.analyze_block(then_branch);
                if let Some(branch) = else_branch {
                    match branch {
                        ElseBranch::Block(block) => self.analyze_block(block),
                        ElseBranch::If(nested) => self.analyze_statement(nested),
                    }
                }
            }
            StmtKind::While { condition, body } => {
                self.analyze_expression(condition);
                self.loop_depth += 1;
                self.analyze_block(body);
                self.loop_depth -= 1;
            }
            StmtKind::For {
                name,
                name_span: _,
                iterable,
                body,
            } => {
                self.analyze_expression(iterable);
                self.scopes.push();
                self.scopes.define(
                    name.clone(),
                    Binding {
                        mutable: false,
                        kind: BindingKind::Variable,
                    },
                );
                self.loop_depth += 1;
                self.analyze_block(body);
                self.loop_depth -= 1;
                self.scopes.pop();
            }
            StmtKind::Try {
                body,
                error_name,
                error_span: _,
                catch_body,
            } => {
                self.analyze_block(body);
                self.scopes.push();
                self.scopes.define(
                    error_name.clone(),
                    Binding {
                        mutable: false,
                        kind: BindingKind::Variable,
                    },
                );
                self.analyze_block(catch_body);
                self.scopes.pop();
            }
            StmtKind::Return { value } => {
                if self.function_depth == 0 {
                    self.diagnostics.push(
                        Diagnostic::new(
                            "`return` can only be used inside a function",
                            statement.span,
                        )
                        .with_label("not inside a function")
                        .with_help("remove `return` or move this code into a function"),
                    );
                }
                if let Some(value) = value {
                    self.analyze_expression(value);
                }
            }
            StmtKind::Break => {
                if self.loop_depth == 0 {
                    self.diagnostics.push(
                        Diagnostic::new("`break` can only be used inside a loop", statement.span)
                            .with_label("not inside a loop")
                            .with_help("use `break` inside a `while` loop"),
                    );
                }
            }
            StmtKind::Continue => {
                if self.loop_depth == 0 {
                    self.diagnostics.push(
                        Diagnostic::new(
                            "`continue` can only be used inside a loop",
                            statement.span,
                        )
                        .with_label("not inside a loop")
                        .with_help("use `continue` inside a `while` loop"),
                    );
                }
            }
            StmtKind::Block(block) => self.analyze_block(block),
            StmtKind::Expression(expression) => self.analyze_expression(expression),
        }
    }

    fn analyze_expression(&mut self, expression: &Expr) {
        match &expression.kind {
            ExprKind::Integer(_) | ExprKind::Float(_) | ExprKind::Bool(_) | ExprKind::String(_) => {
            }
            ExprKind::Array(items) => {
                for item in items {
                    self.analyze_expression(item);
                }
            }
            ExprKind::Map(entries) => {
                let mut keys: Vec<&str> = Vec::new();
                for (key, value) in entries {
                    if keys.contains(&key.as_str()) {
                        self.diagnostics.push(
                            Diagnostic::new(
                                format!("duplicate key `{key}` in map literal"),
                                value.span,
                            )
                            .with_label("this key is already used in the map")
                            .with_help("remove the duplicate entry or rename the key"),
                        );
                    } else {
                        keys.push(key);
                    }
                    self.analyze_expression(value);
                }
            }
            ExprKind::Index { object, index } => {
                self.analyze_expression(object);
                self.analyze_expression(index);
            }
            ExprKind::IndexAssign {
                name,
                name_span,
                index,
                value,
                ..
            } => {
                self.analyze_expression(index);
                self.analyze_expression(value);
                match self.scopes.lookup(name) {
                    None => self.diagnostics.push(
                        Diagnostic::new(format!("undefined variable `{name}`"), *name_span)
                            .with_label("variable not found")
                            .with_help(format!("declare it first with `let mut {name} = ...`")),
                    ),
                    Some(binding) if !binding.mutable => self.diagnostics.push(
                        Diagnostic::new(
                            format!("cannot change an element of immutable variable `{name}`"),
                            *name_span,
                        )
                        .with_label("variable is not declared as `mut`")
                        .with_help(format!("declare it with `let mut {name} = ...`")),
                    ),
                    Some(_) => {}
                }
            }
            ExprKind::Variable(name) => {
                if self.scopes.lookup(name).is_none()
                    && lookup_builtin(name).is_none()
                    && !self.functions.contains_key(name)
                {
                    let help =
                        if lookup_builtin(name).is_some() || self.functions.contains_key(name) {
                            format!("`{name}` is a function; call it as `{name}(...)`")
                        } else {
                            format!("declare it first with `let {name} = ...`")
                        };
                    self.diagnostics.push(
                        Diagnostic::new(format!("undefined variable `{name}`"), expression.span)
                            .with_label("variable not found")
                            .with_help(help),
                    );
                }
            }
            ExprKind::Unary { operand, .. } => self.analyze_expression(operand),
            ExprKind::Binary { left, right, .. } => {
                self.analyze_expression(left);
                self.analyze_expression(right);
            }
            ExprKind::Assign {
                name,
                name_span,
                value,
                ..
            } => {
                self.analyze_expression(value);
                match self.scopes.lookup(name) {
                    None => {
                        self.diagnostics.push(
                            Diagnostic::new(format!("undefined variable `{name}`"), *name_span)
                                .with_label("variable not found")
                                .with_help(format!("declare it first with `let mut {name} = ...`")),
                        );
                    }
                    Some(binding) if !binding.mutable => {
                        let diagnostic = match binding.kind {
                            BindingKind::Parameter => Diagnostic::new(
                                format!("cannot assign to parameter `{name}`"),
                                *name_span,
                            )
                            .with_label("parameters are immutable")
                            .with_help(format!(
                                "declare a mutable local: `let mut {name} = {name}`"
                            )),
                            BindingKind::Variable => Diagnostic::new(
                                format!("cannot assign to immutable variable `{name}`"),
                                *name_span,
                            )
                            .with_label("variable is not declared as `mut`")
                            .with_help(format!(
                                "declare it with `let mut {name} = ...` or shadow it with a new `let` binding"
                            )),
                        };
                        self.diagnostics.push(diagnostic);
                    }
                    Some(_) => {}
                }
            }
            ExprKind::Call { callee, arguments } => {
                for argument in arguments {
                    self.analyze_expression(argument);
                }
                self.analyze_call(callee, arguments.len(), expression.span);
            }
        }
    }

    fn analyze_call(&mut self, callee: &str, argument_count: usize, call_span: Span) {
        if callee == "print" {
            if argument_count == 0 {
                self.diagnostics.push(
                    Diagnostic::new("`print` expects at least one argument", call_span)
                        .with_label("missing value to print")
                        .with_help("pass a value, for example `print(\"hello\")`"),
                );
            }
            return;
        }
        if let Some(builtin) = lookup_builtin(callee) {
            if let Err(diagnostic) = check_arity(builtin, argument_count, call_span) {
                self.diagnostics.push(diagnostic);
            }
            return;
        }
        if let Some(signature) = self.functions.get(callee).cloned() {
            let expected = signature.params.len();
            if expected != argument_count {
                let argument_word = pluralize(expected, "argument", "arguments");
                let provided_word = pluralize(argument_count, "was", "were");
                let signature_text = format!("{callee}({})", signature.params.join(", "));
                self.diagnostics.push(
                    Diagnostic::new(
                        format!(
                            "function `{callee}` expects {expected} {argument_word}, but {argument_count} {provided_word} provided"
                        ),
                        call_span,
                    )
                    .with_label("wrong number of arguments")
                    .with_help(format!("function signature: `{signature_text}`")),
                );
            }
            return;
        }
        if self.scopes.lookup(callee).is_some() {
            return;
        }
        let help = format!("declare it with `fn {callee}(...) {{ ... }}` or check the spelling");
        self.diagnostics.push(
            Diagnostic::new(format!("undefined function `{callee}`"), call_span)
                .with_label("function not found")
                .with_help(help),
        );
    }
}

fn pluralize<'a>(count: usize, singular: &'a str, plural: &'a str) -> &'a str {
    if count == 1 { singular } else { plural }
}
