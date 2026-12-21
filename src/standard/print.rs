use std::io::Write;

use crate::diagnostics::{Diagnostic, Span};
use crate::runtime::Value;

use super::format::render_template;

pub fn print(
    arguments: &[(Value, Span)],
    call_span: Span,
    output: &mut dyn Write,
) -> Result<(), Diagnostic> {
    let Some((first, first_span)) = arguments.first() else {
        return Err(
            Diagnostic::new("`print` expects at least one argument", call_span)
                .with_label("missing value to print")
                .with_help("pass a value, for example `print(\"hello\")`"),
        );
    };

    let text = match first {
        Value::String(template) => {
            let values: Vec<Value> = arguments[1..]
                .iter()
                .map(|(value, _)| value.clone())
                .collect();
            render_template(template, &values).map_err(|error| {
                Diagnostic::new(
                    format!("invalid format string: {}", error.message),
                    call_span,
                )
                .with_label("cannot format printed text")
                .with_help(error.help)
            })?
        }
        value if arguments.len() == 1 => value.display_string(),
        value => {
            return Err(Diagnostic::new(
                format!(
                    "format string must be a string, found {}",
                    value.type_name()
                ),
                *first_span,
            )
            .with_label("expected a string as the first argument")
            .with_help("when printing several values, start with a string template"));
        }
    };

    writeln!(output, "{text}").map_err(|error| {
        Diagnostic::without_span(format!("failed to write program output: {error}"))
    })
}
