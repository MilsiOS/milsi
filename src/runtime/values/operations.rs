use std::cmp::Ordering;

use crate::compiler::ast::{BinaryOperator, UnaryOperator};
use crate::diagnostics::{Diagnostic, Span};

use super::value::Value;

pub fn apply_unary(
    operator: UnaryOperator,
    operand: Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    match operator {
        UnaryOperator::Negate => match operand {
            Value::Integer(value) => value.checked_neg().map(Value::Integer).ok_or_else(|| {
                Diagnostic::new("integer overflow in unary `-`", span)
                    .with_label("value is outside the 64-bit integer range")
                    .with_help("use a floating-point value or a smaller operand")
            }),
            Value::Float(value) => Ok(Value::Float(-value)),
            other => Err(Diagnostic::new(
                format!("operator `-` cannot be applied to {}", other.type_name()),
                span,
            )
            .with_label("numeric operand expected")
            .with_help("use unary `-` only with integers or floats")),
        },
        UnaryOperator::Not => match operand {
            Value::Bool(value) => Ok(Value::Bool(!value)),
            other => Err(Diagnostic::new(
                format!("operator `!` cannot be applied to {}", other.type_name()),
                span,
            )
            .with_label("boolean operand expected")
            .with_help("use `!` only with `true` or `false`")),
        },
    }
}

pub fn apply_binary(
    operator: BinaryOperator,
    left: Value,
    right: Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    match operator {
        BinaryOperator::Add => add(left, right, span),
        BinaryOperator::Subtract
        | BinaryOperator::Multiply
        | BinaryOperator::Divide
        | BinaryOperator::Remainder => numeric(operator, left, right, span),
        BinaryOperator::Equal => Ok(Value::Bool(left.equals(&right))),
        BinaryOperator::NotEqual => Ok(Value::Bool(!left.equals(&right))),
        BinaryOperator::Less
        | BinaryOperator::LessEqual
        | BinaryOperator::Greater
        | BinaryOperator::GreaterEqual => compare(operator, left, right, span),
        BinaryOperator::And | BinaryOperator::Or => logical(operator, left, right, span),
    }
}

pub fn logical_operand(
    operator: BinaryOperator,
    value: &Value,
    span: Span,
) -> Result<bool, Diagnostic> {
    match value {
        Value::Bool(flag) => Ok(*flag),
        other => Err(Diagnostic::new(
            format!(
                "operator `{}` expects boolean operands, found {}",
                operator.symbol(),
                other.type_name()
            ),
            span,
        )
        .with_label("boolean expected")
        .with_help("combine conditions such as `a > 0 && b < 10`")),
    }
}

fn add(left: Value, right: Value, span: Span) -> Result<Value, Diagnostic> {
    match (left, right) {
        (Value::String(mut left), right) => {
            left.push_str(&right.display_string());
            Ok(Value::String(left))
        }
        (left, Value::String(right)) => {
            Ok(Value::String(format!("{}{}", left.display_string(), right)))
        }
        (Value::Integer(left), Value::Integer(right)) => left
            .checked_add(right)
            .map(Value::Integer)
            .ok_or_else(|| integer_overflow("+", span)),
        (Value::Integer(left), Value::Float(right)) => finite_float(left as f64 + right, "+", span),
        (Value::Float(left), Value::Integer(right)) => finite_float(left + right as f64, "+", span),
        (Value::Float(left), Value::Float(right)) => finite_float(left + right, "+", span),
        (left, right) => Err(type_error(BinaryOperator::Add, &left, &right, span)),
    }
}

fn finite_float(value: f64, operator: &str, span: Span) -> Result<Value, Diagnostic> {
    if value.is_finite() {
        Ok(Value::Float(value))
    } else {
        Err(
            Diagnostic::new(format!("floating-point overflow in `{operator}`"), span)
                .with_label("result is not a finite number")
                .with_help("use smaller operands"),
        )
    }
}

fn numeric(
    operator: BinaryOperator,
    left: Value,
    right: Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    match (left, right) {
        (Value::Integer(left), Value::Integer(right)) => {
            integer_operation(operator, left, right, span)
        }
        (Value::Integer(left), Value::Float(right)) => {
            float_operation(operator, left as f64, right, span)
        }
        (Value::Float(left), Value::Integer(right)) => {
            float_operation(operator, left, right as f64, span)
        }
        (Value::Float(left), Value::Float(right)) => float_operation(operator, left, right, span),
        (left, right) => Err(type_error(operator, &left, &right, span)),
    }
}

fn integer_operation(
    operator: BinaryOperator,
    left: i64,
    right: i64,
    span: Span,
) -> Result<Value, Diagnostic> {
    let result = match operator {
        BinaryOperator::Subtract => left.checked_sub(right),
        BinaryOperator::Multiply => left.checked_mul(right),
        BinaryOperator::Divide => {
            if right == 0 {
                return Err(division_by_zero(span, "division"));
            }
            left.checked_div(right)
        }
        BinaryOperator::Remainder => {
            if right == 0 {
                return Err(division_by_zero(span, "remainder"));
            }
            left.checked_rem(right)
        }
        _ => None,
    };
    result
        .map(Value::Integer)
        .ok_or_else(|| integer_overflow(operator.symbol(), span))
}

fn float_operation(
    operator: BinaryOperator,
    left: f64,
    right: f64,
    span: Span,
) -> Result<Value, Diagnostic> {
    let result = match operator {
        BinaryOperator::Subtract => left - right,
        BinaryOperator::Multiply => left * right,
        BinaryOperator::Divide => {
            if right == 0.0 {
                return Err(division_by_zero(span, "division"));
            }
            left / right
        }
        BinaryOperator::Remainder => {
            if right == 0.0 {
                return Err(division_by_zero(span, "remainder"));
            }
            left % right
        }
        _ => return Err(integer_overflow(operator.symbol(), span)),
    };
    if result.is_finite() {
        Ok(Value::Float(result))
    } else {
        Err(Diagnostic::new(
            format!("floating-point overflow in `{}`", operator.symbol()),
            span,
        )
        .with_label("result is not a finite number")
        .with_help("use smaller operands"))
    }
}

fn compare(
    operator: BinaryOperator,
    left: Value,
    right: Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    let ordering = match (&left, &right) {
        (Value::Integer(left), Value::Integer(right)) => Some(left.cmp(right)),
        (Value::Float(left), Value::Float(right)) => left.partial_cmp(right),
        (Value::Integer(left), Value::Float(right)) => (*left as f64).partial_cmp(right),
        (Value::Float(left), Value::Integer(right)) => left.partial_cmp(&(*right as f64)),
        (Value::String(left), Value::String(right)) => Some(left.cmp(right)),
        _ => {
            return Err(Diagnostic::new(
                format!(
                    "cannot compare {} and {} with `{}`",
                    left.type_name(),
                    right.type_name(),
                    operator.symbol()
                ),
                span,
            )
            .with_label("incompatible operand types")
            .with_help("compare two numbers or two strings"));
        }
    };
    let result = matches!(
        (operator, ordering),
        (BinaryOperator::Less, Some(Ordering::Less))
            | (
                BinaryOperator::LessEqual,
                Some(Ordering::Less | Ordering::Equal)
            )
            | (BinaryOperator::Greater, Some(Ordering::Greater))
            | (
                BinaryOperator::GreaterEqual,
                Some(Ordering::Greater | Ordering::Equal)
            )
    );
    Ok(Value::Bool(result))
}

fn logical(
    operator: BinaryOperator,
    left: Value,
    right: Value,
    span: Span,
) -> Result<Value, Diagnostic> {
    let left = match left {
        Value::Bool(value) => value,
        other => return Err(logical_operand(operator, &other, span).unwrap_err()),
    };
    let right = match right {
        Value::Bool(value) => value,
        other => return Err(logical_operand(operator, &other, span).unwrap_err()),
    };
    Ok(Value::Bool(match operator {
        BinaryOperator::And => left && right,
        BinaryOperator::Or => left || right,
        _ => false,
    }))
}

fn type_error(operator: BinaryOperator, left: &Value, right: &Value, span: Span) -> Diagnostic {
    let help = match operator {
        BinaryOperator::Add => {
            "use `+` with two numbers, or include a string to join values as text"
        }
        _ => "use arithmetic operators only with integers or floats",
    };
    Diagnostic::new(
        format!(
            "operator `{}` cannot be applied to {} and {}",
            operator.symbol(),
            left.type_name(),
            right.type_name()
        ),
        span,
    )
    .with_label(format!("invalid operands for `{}`", operator.symbol()))
    .with_help(help)
}

fn integer_overflow(operator: &str, span: Span) -> Diagnostic {
    Diagnostic::new(format!("integer overflow in `{operator}`"), span)
        .with_label("value is outside the 64-bit integer range")
        .with_help("use floating-point values or smaller operands")
}

fn division_by_zero(span: Span, operation: &str) -> Diagnostic {
    Diagnostic::new(format!("{operation} by zero"), span)
        .with_label("the right operand is zero")
        .with_help("check the divisor before dividing")
}
