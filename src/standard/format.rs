use crate::runtime::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatError {
    pub message: String,
    pub help: &'static str,
}

const PLACEHOLDER_HELP: &str = "use `{}` for a value and `{{` or `}}` for literal braces";
const COUNT_HELP: &str = "match every `{}` placeholder with exactly one argument";

pub fn render_template(template: &str, arguments: &[Value]) -> Result<String, FormatError> {
    let placeholders = validate_template(template)?;
    let provided = arguments.len();
    if placeholders != provided {
        let message = if placeholders > provided {
            format!(
                "format string expects {placeholders} {}, but {provided} {} provided",
                placeholder_word(placeholders),
                verb_for(provided)
            )
        } else {
            format!(
                "format string uses {placeholders} {}, but {provided} {} {} provided",
                placeholder_word(placeholders),
                argument_word(provided),
                verb_for(provided)
            )
        };
        return Err(FormatError {
            message,
            help: COUNT_HELP,
        });
    }

    let mut output = String::with_capacity(template.len());
    let mut arguments = arguments.iter();
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => match chars.peek() {
                Some('{') => {
                    chars.next();
                    output.push('{');
                }
                Some('}') => {
                    chars.next();
                    if let Some(value) = arguments.next() {
                        output.push_str(&value.display_string());
                    }
                }
                _ => {}
            },
            '}' => {
                if chars.peek() == Some(&'}') {
                    chars.next();
                }
                output.push('}');
            }
            other => output.push(other),
        }
    }
    Ok(output)
}

fn validate_template(template: &str) -> Result<usize, FormatError> {
    let mut placeholders = 0;
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '{' => match chars.peek() {
                Some('{') => {
                    chars.next();
                }
                Some('}') => {
                    chars.next();
                    placeholders += 1;
                }
                Some(_) => {
                    return Err(FormatError {
                        message: "only `{}` placeholders are supported".to_string(),
                        help: PLACEHOLDER_HELP,
                    });
                }
                None => {
                    return Err(FormatError {
                        message: "unmatched `{` in format string".to_string(),
                        help: PLACEHOLDER_HELP,
                    });
                }
            },
            '}' => match chars.peek() {
                Some('}') => {
                    chars.next();
                }
                _ => {
                    return Err(FormatError {
                        message: "unmatched `}` in format string".to_string(),
                        help: "write `}}` to print a literal `}`",
                    });
                }
            },
            _ => {}
        }
    }
    Ok(placeholders)
}

fn placeholder_word(count: usize) -> &'static str {
    if count == 1 {
        "placeholder"
    } else {
        "placeholders"
    }
}

fn argument_word(count: usize) -> &'static str {
    if count == 1 { "argument" } else { "arguments" }
}

fn verb_for(count: usize) -> &'static str {
    if count == 1 { "was" } else { "were" }
}
