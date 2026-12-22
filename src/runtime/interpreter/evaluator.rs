use crate::compiler::ast::{AssignOperator, BinaryOperator, Expr, ExprKind};
use crate::diagnostics::{Diagnostic, Span};
use crate::runtime::values::{Value, apply_binary, apply_unary, logical_operand};
use crate::runtime::variables::{AssignError, Environment};
use crate::standard::builtins::{call as call_builtin, check_arity, lookup as lookup_builtin};

use super::Interpreter;

impl Interpreter<'_, '_> {
    pub(super) fn evaluate(
        &mut self,
        expression: &Expr,
        environment: &mut Environment,
    ) -> Result<Value, Diagnostic> {
        match &expression.kind {
            ExprKind::Integer(value) => Ok(Value::Integer(*value)),
            ExprKind::Float(value) => Ok(Value::Float(*value)),
            ExprKind::Bool(value) => Ok(Value::Bool(*value)),
            ExprKind::String(value) => Ok(Value::String(value.clone())),
            ExprKind::Variable(name) => {
                if let Some(value) = environment.get(name) {
                    return Ok(value);
                }
                if lookup_builtin(name).is_some() || self.functions.get(name).is_some() {
                    return Ok(Value::Function(name.clone()));
                }
                Err(
                    Diagnostic::new(format!("undefined variable `{name}`"), expression.span)
                        .with_label("variable is not available at this point")
                        .with_help("declare and initialize the variable before using it"),
                )
            }
            ExprKind::Unary { operator, operand } => {
                let value = self.evaluate(operand, environment)?;
                apply_unary(*operator, value, expression.span)
            }
            ExprKind::Binary {
                left,
                operator,
                right,
            } => self.evaluate_binary(*operator, left, right, environment, expression.span),
            ExprKind::Assign {
                name,
                name_span,
                operator,
                value,
            } => self.evaluate_assignment(
                name,
                *name_span,
                *operator,
                value,
                environment,
                expression.span,
            ),
            ExprKind::Array(items) => {
                let mut values = Vec::with_capacity(items.len());
                for item in items {
                    values.push(self.evaluate(item, environment)?);
                }
                Ok(Value::Array(values))
            }
            ExprKind::Map(entries) => {
                let mut values = Vec::with_capacity(entries.len());
                for (key, item) in entries {
                    values.push((key.clone(), self.evaluate(item, environment)?));
                }
                Ok(Value::Map(values))
            }
            ExprKind::Index { object, index } => {
                let target = self.evaluate(object, environment)?;
                let position = self.evaluate(index, environment)?;
                self.evaluate_index(target, position, object.span, index.span)
            }
            ExprKind::IndexAssign {
                name,
                name_span,
                index,
                operator,
                value,
            } => self.evaluate_index_assignment(
                name,
                *name_span,
                index,
                *operator,
                value,
                environment,
                expression.span,
            ),
            ExprKind::Call { callee, arguments } => {
                self.evaluate_call(callee, arguments, environment, expression.span)
            }
        }
    }

    fn evaluate_input(
        &mut self,
        arguments: &[Expr],
        environment: &mut Environment,
    ) -> Result<Value, Diagnostic> {
        let prompt = match arguments.first() {
            Some(expression) => match self.evaluate(expression, environment)? {
                Value::String(text) => Some(text),
                other => {
                    return Err(Diagnostic::new(
                        format!(
                            "`input` expects a string prompt, found {}",
                            other.type_name()
                        ),
                        expression.span,
                    )
                    .with_label("prompt must be a string")
                    .with_help("pass text, for example `input(\"Name: \")`"));
                }
            },
            None => None,
        };
        self.read_input(prompt.as_deref())
    }

    fn evaluate_index(
        &mut self,
        target: Value,
        position: Value,
        object_span: Span,
        index_span: Span,
    ) -> Result<Value, Diagnostic> {
        match target {
            Value::Array(items) => {
                let index = integer_index(&position, index_span, "array")?;
                let resolved = resolve_index(index, items.len(), index_span, "array")?;
                Ok(items[resolved].clone())
            }
            Value::String(text) => {
                let index = integer_index(&position, index_span, "string")?;
                let characters: Vec<char> = text.chars().collect();
                let resolved = resolve_index(index, characters.len(), index_span, "string")?;
                Ok(Value::String(characters[resolved].to_string()))
            }
            Value::Map(entries) => {
                let Value::String(key) = &position else {
                    return Err(Diagnostic::new(
                        format!("map key must be a string, found `{}`", position.type_name()),
                        index_span,
                    )
                    .with_label("string key expected")
                    .with_help("read a value with a key such as `person[\"name\"]`"));
                };
                entries
                    .iter()
                    .find(|(existing, _)| existing == key)
                    .map(|(_, value)| value.clone())
                    .ok_or_else(|| {
                        Diagnostic::new(format!("map has no key `{key}`"), index_span)
                            .with_label("key not found")
                            .with_help("check the key or test it with `has(map, key)`")
                    })
            }
            other => Err(Diagnostic::new(
                format!("cannot index a value of type `{}`", other.type_name()),
                object_span,
            )
            .with_label("only arrays, strings and maps support indexing")
            .with_help("use an array, a string or a map")),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn evaluate_index_assignment(
        &mut self,
        name: &str,
        name_span: Span,
        index: &Expr,
        operator: AssignOperator,
        value: &Expr,
        environment: &mut Environment,
        span: Span,
    ) -> Result<Value, Diagnostic> {
        let current = environment
            .get(name)
            .ok_or_else(|| undefined_assignment_target(name, name_span, true))?;
        let position = self.evaluate(index, environment)?;
        let right = self.evaluate(value, environment)?;
        let updated = match current {
            Value::Array(mut items) => {
                let target = integer_index(&position, index.span, "array")?;
                let resolved = resolve_index(target, items.len(), index.span, "array")?;
                let previous = items[resolved].clone();
                let next = combine(operator, previous, right, span)?;
                items[resolved] = next;
                Value::Array(items)
            }
            Value::Map(mut entries) => {
                let Value::String(key) = position else {
                    return Err(Diagnostic::new(
                        format!("map key must be a string, found `{}`", position.type_name()),
                        index.span,
                    )
                    .with_label("string key expected")
                    .with_help("write a value with a key such as `person[\"name\"] = \"Ada\"`"));
                };
                let previous = entries
                    .iter()
                    .find(|(existing, _)| existing == &key)
                    .map(|(_, value)| value.clone());
                let next = match (operator, previous) {
                    (AssignOperator::Assign, _) => right,
                    (_, Some(previous)) => apply_binary(
                        operator.binary_operator().unwrap_or(BinaryOperator::Add),
                        previous,
                        right,
                        span,
                    )?,
                    (_, None) => {
                        return Err(
                            Diagnostic::new(format!("map has no key `{key}`"), index.span)
                                .with_label("cannot update a missing key")
                                .with_help(
                                    "assign the key first, for example `person[\"age\"] = 1`",
                                ),
                        );
                    }
                };
                match entries.iter_mut().find(|(existing, _)| existing == &key) {
                    Some(entry) => entry.1 = next,
                    None => entries.push((key, next)),
                }
                Value::Map(entries)
            }
            Value::String(_) => {
                return Err(
                    Diagnostic::new("cannot change one character of a string", span)
                        .with_label("strings are immutable")
                        .with_help("build a new string from parts with `+`"),
                );
            }
            other => {
                return Err(Diagnostic::new(
                    format!("cannot assign an element of {}", other.type_name()),
                    span,
                )
                .with_label("only arrays and maps have elements")
                .with_help("use an array or a map"));
            }
        };
        match environment.assign(name, updated.clone()) {
            Ok(()) => Ok(updated),
            Err(AssignError::NotFound) => Err(undefined_assignment_target(name, name_span, true)),
            Err(AssignError::Immutable) => Err(Diagnostic::new(
                format!("cannot change an element of immutable variable `{name}`"),
                name_span,
            )
            .with_label("variable is not declared as `mut`")
            .with_help(format!("declare it with `let mut {name} = ...`"))),
        }
    }

    fn evaluate_binary(
        &mut self,
        operator: BinaryOperator,
        left: &Expr,
        right: &Expr,
        environment: &mut Environment,
        span: crate::diagnostics::Span,
    ) -> Result<Value, Diagnostic> {
        if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
            let left_value = self.evaluate(left, environment)?;
            let left_bool = logical_operand(operator, &left_value, left.span)?;
            if operator == BinaryOperator::And && !left_bool {
                return Ok(Value::Bool(false));
            }
            if operator == BinaryOperator::Or && left_bool {
                return Ok(Value::Bool(true));
            }
            let right_value = self.evaluate(right, environment)?;
            let right_bool = logical_operand(operator, &right_value, right.span)?;
            return Ok(Value::Bool(right_bool));
        }
        let left_value = self.evaluate(left, environment)?;
        let right_value = self.evaluate(right, environment)?;
        apply_binary(operator, left_value, right_value, span)
    }

    fn evaluate_assignment(
        &mut self,
        name: &str,
        name_span: crate::diagnostics::Span,
        operator: AssignOperator,
        value: &Expr,
        environment: &mut Environment,
        span: crate::diagnostics::Span,
    ) -> Result<Value, Diagnostic> {
        let right = self.evaluate(value, environment)?;
        let result = match operator.binary_operator() {
            Some(binary_operator) => {
                let current = environment
                    .get(name)
                    .ok_or_else(|| undefined_assignment_target(name, name_span, false))?;
                apply_binary(binary_operator, current, right, span)?
            }
            None => right,
        };
        match environment.assign(name, result.clone()) {
            Ok(()) => Ok(result),
            Err(AssignError::NotFound) => Err(undefined_assignment_target(name, name_span, true)),
            Err(AssignError::Immutable) => Err(Diagnostic::new(
                format!("cannot assign to immutable variable `{name}`"),
                name_span,
            )
            .with_label("variable is not declared as `mut`")
            .with_help(format!("declare it with `let mut {name} = ...`"))),
        }
    }

    fn evaluate_call(
        &mut self,
        callee: &str,
        arguments: &[Expr],
        environment: &mut Environment,
        call_span: crate::diagnostics::Span,
    ) -> Result<Value, Diagnostic> {
        let target = self.resolve_callee(callee, environment, call_span)?;
        if target == "input" {
            return self.evaluate_input(arguments, environment);
        }
        if target == "print" {
            let mut evaluated = Vec::with_capacity(arguments.len());
            for argument in arguments {
                let value = self.evaluate(argument, environment)?;
                evaluated.push((value, argument.span));
            }
            self.write_print(&evaluated, call_span)?;
            return Ok(Value::Unit);
        }
        let builtin = lookup_builtin(&target);
        let function = if builtin.is_some() {
            None
        } else {
            self.functions.get(&target)
        };
        let mut values = Vec::with_capacity(arguments.len());
        for argument in arguments {
            values.push(self.evaluate(argument, environment)?);
        }
        if let Some(builtin) = builtin {
            check_arity(builtin, values.len(), call_span)?;
            return call_builtin(&target, values, call_span);
        }
        match function {
            Some(function) => self.call_function(function, values, call_span),
            None => Err(
                Diagnostic::new(format!("undefined function `{target}`"), call_span)
                    .with_label("function not found")
                    .with_help(format!("declare it with `fn {target}(...) {{ ... }}`")),
            ),
        }
    }

    fn resolve_callee(
        &self,
        callee: &str,
        environment: &Environment,
        call_span: Span,
    ) -> Result<String, Diagnostic> {
        if lookup_builtin(callee).is_some() || self.functions.get(callee).is_some() {
            return Ok(callee.to_string());
        }
        match environment.get(callee) {
            Some(Value::Function(target)) => Ok(target),
            Some(other) => Err(Diagnostic::new(
                format!("`{callee}` is a {}, not a function", other.type_name()),
                call_span,
            )
            .with_label("value is not callable")
            .with_help("assign a function name to the variable, for example `let run = greet`")),
            None => Err(
                Diagnostic::new(format!("undefined function `{callee}`"), call_span)
                    .with_label("function not found")
                    .with_help(format!("declare it with `fn {callee}(...) {{ ... }}`")),
            ),
        }
    }
}

fn integer_index(position: &Value, span: Span, target: &str) -> Result<i64, Diagnostic> {
    match position {
        Value::Integer(index) => Ok(*index),
        other => Err(Diagnostic::new(
            format!(
                "{target} index must be an integer, found `{}`",
                other.type_name()
            ),
            span,
        )
        .with_label("integer index expected")
        .with_help("use a whole number, for example `items[0]`")),
    }
}

fn resolve_index(index: i64, length: usize, span: Span, target: &str) -> Result<usize, Diagnostic> {
    let length = length as i64;
    let resolved = if index < 0 { length + index } else { index };
    if resolved < 0 || resolved >= length {
        let article = if target == "array" { "an" } else { "a" };
        return Err(Diagnostic::new(
            format!("index {index} is out of bounds for {article} {target} of length {length}"),
            span,
        )
        .with_label(format!("index outside the {target}"))
        .with_help(format!(
            "valid indexes are 0 to {}",
            if length == 0 { 0 } else { length - 1 }
        )));
    }
    Ok(resolved as usize)
}

fn combine(
    operator: AssignOperator,
    previous: Value,
    right: Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    match operator.binary_operator() {
        Some(binary) => apply_binary(binary, previous, right, span),
        None => Ok(right),
    }
}

fn undefined_assignment_target(
    name: &str,
    span: crate::diagnostics::Span,
    mutable_hint: bool,
) -> Diagnostic {
    let help = if mutable_hint {
        format!("declare it first with `let mut {name} = ...`")
    } else {
        format!("declare it first with `let {name} = ...`")
    };
    Diagnostic::new(format!("undefined variable `{name}`"), span)
        .with_label("variable not found")
        .with_help(help)
}
