use crate::compiler::ast::{AssignOperator, BinaryOperator, Expr, ExprKind};
use crate::diagnostics::Diagnostic;
use crate::runtime::values::{Value, apply_binary, apply_unary, logical_operand};
use crate::runtime::variables::{AssignError, Environment};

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
            ExprKind::Variable(name) => environment.get(name).ok_or_else(|| {
                Diagnostic::new(format!("undefined variable `{name}`"), expression.span)
                    .with_label("variable is not available at this point")
                    .with_help("declare and initialize the variable before using it")
            }),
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
            ExprKind::Call { callee, arguments } => {
                self.evaluate_call(callee, arguments, environment, expression.span)
            }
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
        let function = if callee == "print" {
            None
        } else {
            Some(self.functions.get(callee).ok_or_else(|| {
                Diagnostic::new(format!("undefined function `{callee}`"), call_span)
                    .with_label("function not found")
                    .with_help(format!("declare it with `fn {callee}(...) {{ ... }}`"))
            })?)
        };
        let mut evaluated = Vec::with_capacity(arguments.len());
        for argument in arguments {
            let value = self.evaluate(argument, environment)?;
            evaluated.push((value, argument.span));
        }
        if let Some(function) = function {
            let values = evaluated.into_iter().map(|(value, _)| value).collect();
            return self.call_function(function, values, call_span);
        }
        self.write_print(&evaluated, call_span)?;
        Ok(Value::Unit)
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
