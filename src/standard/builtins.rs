use crate::diagnostics::{Diagnostic, Span};
use crate::runtime::Value;

pub struct Builtin {
    pub name: &'static str,
    pub min_args: usize,
    pub max_args: usize,
}

pub const BUILTINS: &[Builtin] = &[
    Builtin {
        name: "print",
        min_args: 1,
        max_args: usize::MAX,
    },
    Builtin {
        name: "input",
        min_args: 0,
        max_args: 1,
    },
    Builtin {
        name: "len",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "type",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "str",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "int",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "float",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "bool",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "abs",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "sqrt",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "min",
        min_args: 2,
        max_args: 2,
    },
    Builtin {
        name: "max",
        min_args: 2,
        max_args: 2,
    },
    Builtin {
        name: "push",
        min_args: 2,
        max_args: 2,
    },
    Builtin {
        name: "first",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "last",
        min_args: 1,
        max_args: 1,
    },
    Builtin {
        name: "contains",
        min_args: 2,
        max_args: 2,
    },
];

pub fn lookup(name: &str) -> Option<&'static Builtin> {
    BUILTINS.iter().find(|builtin| builtin.name == name)
}

pub fn check_arity(builtin: &Builtin, count: usize, span: Span) -> Result<(), Diagnostic> {
    if count >= builtin.min_args && count <= builtin.max_args {
        return Ok(());
    }
    let expected = if builtin.min_args == builtin.max_args {
        builtin.min_args.to_string()
    } else if builtin.max_args == usize::MAX {
        format!("at least {}", builtin.min_args)
    } else {
        format!("{} to {}", builtin.min_args, builtin.max_args)
    };
    let argument_word = if builtin.max_args == 1 {
        "argument"
    } else {
        "arguments"
    };
    Err(Diagnostic::new(
        format!(
            "`{}` expects {expected} {argument_word}, but {count} {} provided",
            builtin.name,
            if count == 1 { "was" } else { "were" }
        ),
        span,
    )
    .with_label("wrong number of arguments")
    .with_help(format!("builtin signature: `{}`", signature(builtin))))
}

pub fn signature(builtin: &Builtin) -> String {
    let params = if builtin.max_args == usize::MAX {
        "value, ...".to_string()
    } else {
        (0..builtin.max_args)
            .map(|index| ["value", "other"][index.min(1)])
            .collect::<Vec<_>>()
            .join(", ")
    };
    format!("{}({params})", builtin.name)
}

pub fn call(name: &str, arguments: Vec<Value>, span: Span) -> Result<Value, Diagnostic> {
    match name {
        "len" => match &arguments[0] {
            Value::String(text) => Ok(Value::Integer(text.chars().count() as i64)),
            Value::Array(items) => Ok(Value::Integer(items.len() as i64)),
            other => Err(type_error(name, &["string", "array"], other, span)),
        },
        "type" => Ok(Value::String(arguments[0].type_name().to_string())),
        "str" => Ok(Value::String(arguments[0].display_string())),
        "int" => to_int(&arguments[0], span),
        "float" => to_float(&arguments[0], span),
        "bool" => to_bool(&arguments[0], span),
        "abs" => match &arguments[0] {
            Value::Integer(value) => value
                .checked_abs()
                .map(Value::Integer)
                .ok_or_else(|| error(name, "integer overflow in `abs`", span)),
            Value::Float(value) => Ok(Value::Float(value.abs())),
            other => Err(type_error(name, &["integer", "float"], other, span)),
        },
        "sqrt" => match &arguments[0] {
            Value::Integer(value) if *value >= 0 => Ok(Value::Float((*value as f64).sqrt())),
            Value::Float(value) if *value >= 0.0 => Ok(Value::Float(value.sqrt())),
            Value::Integer(_) | Value::Float(_) => Err(error(
                name,
                "cannot take the square root of a negative number",
                span,
            )),
            other => Err(type_error(name, &["integer", "float"], other, span)),
        },
        "min" | "max" => numeric_pair(name, &arguments[0], &arguments[1], span),
        "push" => match &arguments[0] {
            Value::Array(items) => {
                let mut result = items.clone();
                result.push(arguments[1].clone());
                Ok(Value::Array(result))
            }
            other => Err(type_error(name, &["array"], other, span)),
        },
        "first" => match &arguments[0] {
            Value::Array(items) => Ok(items.first().cloned().unwrap_or(Value::Unit)),
            other => Err(type_error(name, &["array"], other, span)),
        },
        "last" => match &arguments[0] {
            Value::Array(items) => Ok(items.last().cloned().unwrap_or(Value::Unit)),
            other => Err(type_error(name, &["array"], other, span)),
        },
        "contains" => contains(&arguments[0], &arguments[1], span),
        _ => Err(error(name, "unknown builtin function", span)),
    }
}

fn to_int(value: &Value, span: Span) -> Result<Value, Diagnostic> {
    match value {
        Value::Integer(_) => Ok(value.clone()),
        Value::Float(number) => Ok(Value::Integer(*number as i64)),
        Value::Bool(flag) => Ok(Value::Integer(i64::from(*flag))),
        Value::String(text) => text.parse::<i64>().map(Value::Integer).map_err(|_| {
            error(
                "int",
                &format!("cannot convert `{text}` to an integer"),
                span,
            )
        }),
        other => Err(type_error(
            "int",
            &["integer", "float", "bool", "string"],
            other,
            span,
        )),
    }
}

fn to_float(value: &Value, span: Span) -> Result<Value, Diagnostic> {
    match value {
        Value::Integer(number) => Ok(Value::Float(*number as f64)),
        Value::Float(_) => Ok(value.clone()),
        Value::Bool(flag) => Ok(Value::Float(if *flag { 1.0 } else { 0.0 })),
        Value::String(text) => text.parse::<f64>().map(Value::Float).map_err(|_| {
            error(
                "float",
                &format!("cannot convert `{text}` to a float"),
                span,
            )
        }),
        other => Err(type_error(
            "float",
            &["integer", "float", "bool", "string"],
            other,
            span,
        )),
    }
}

fn to_bool(value: &Value, span: Span) -> Result<Value, Diagnostic> {
    match value {
        Value::Bool(_) => Ok(value.clone()),
        Value::Integer(number) => Ok(Value::Bool(*number != 0)),
        Value::String(text) => match text.as_str() {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(error(
                "bool",
                &format!("cannot convert `{text}` to a boolean"),
                span,
            )),
        },
        other => Err(type_error(
            "bool",
            &["integer", "bool", "string"],
            other,
            span,
        )),
    }
}

fn numeric_pair(name: &str, left: &Value, right: &Value, span: Span) -> Result<Value, Diagnostic> {
    let ordering = match (left, right) {
        (Value::Integer(a), Value::Integer(b)) => Some(a.cmp(b)),
        (Value::Integer(a), Value::Float(b)) => (*a as f64).partial_cmp(b),
        (Value::Float(a), Value::Integer(b)) => a.partial_cmp(&(*b as f64)),
        (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
        _ => return Err(type_error(name, &["integer", "float"], left, span)),
    };
    let Some(ordering) = ordering else {
        return Err(error(name, "cannot compare these numbers", span));
    };
    let take_left = if name == "min" {
        ordering != std::cmp::Ordering::Greater
    } else {
        ordering != std::cmp::Ordering::Less
    };
    Ok(if take_left {
        left.clone()
    } else {
        right.clone()
    })
}

fn contains(haystack: &Value, needle: &Value, span: Span) -> Result<Value, Diagnostic> {
    match (haystack, needle) {
        (Value::String(text), Value::String(part)) => Ok(Value::Bool(text.contains(part))),
        (Value::Array(items), value) => {
            Ok(Value::Bool(items.iter().any(|item| item.equals(value))))
        }
        (other, _) => Err(type_error("contains", &["string", "array"], other, span)),
    }
}

fn error(name: &str, message: &str, span: Span) -> Diagnostic {
    Diagnostic::new(format!("`{name}`: {message}"), span)
        .with_label("invalid argument")
        .with_help("check the argument types and values")
}

fn type_error(name: &str, expected: &[&str], found: &Value, span: Span) -> Diagnostic {
    let expected = expected
        .iter()
        .map(|kind| format!("`{kind}`"))
        .collect::<Vec<_>>()
        .join(" or ");
    error(
        name,
        &format!("expected {expected}, found {}", found.type_name()),
        span,
    )
}
