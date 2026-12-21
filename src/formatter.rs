const INDENT: &str = "    ";

pub fn format_source(text: &str) -> String {
    let mut output = String::with_capacity(text.len() + 64);
    let mut depth = 0usize;
    let mut in_block_comment = false;

    for line in text.lines() {
        let (content, comment) = split_comment(line, &mut in_block_comment);
        let trimmed = content.trim();
        if trimmed.is_empty() {
            if !comment.is_empty() {
                output.push_str(&format!("{}{}\n", INDENT.repeat(depth), comment.trim()));
            } else {
                output.push('\n');
            }
            continue;
        }

        let (opens, closes, leading_closes) = brace_counts(trimmed);
        depth = depth.saturating_sub(leading_closes);
        let mut result = format!("{}{}", INDENT.repeat(depth), trimmed);
        if !comment.is_empty() {
            result.push(' ');
            result.push_str(comment.trim());
        }
        output.push_str(&result);
        output.push('\n');
        depth = depth.saturating_add(opens);
        depth = depth.saturating_sub(closes.saturating_sub(leading_closes));
    }

    if !text.ends_with('\n') && output.ends_with('\n') {
        output.pop();
    }
    output
}

fn split_comment<'a>(line: &'a str, in_block: &mut bool) -> (&'a str, &'a str) {
    let mut quote = false;
    let mut escaped = false;
    let bytes = line.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let ch = bytes[index] as char;
        if quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quote = false;
            }
            index += 1;
            continue;
        }
        if ch == '"' {
            quote = true;
            index += 1;
            continue;
        }
        if *in_block {
            if ch == '*' && index + 1 < bytes.len() && bytes[index + 1] == b'/' {
                *in_block = false;
                index += 2;
                continue;
            }
            index += 1;
            continue;
        }
        if ch == '/' && index + 1 < bytes.len() {
            let next = bytes[index + 1] as char;
            if next == '/' {
                return (&line[..index], &line[index..]);
            }
            if next == '*' {
                *in_block = true;
                index += 2;
                continue;
            }
        }
        index += 1;
    }
    (line, "")
}

fn brace_counts(text: &str) -> (usize, usize, usize) {
    let mut opens = 0usize;
    let mut closes = 0usize;
    let mut leading = 0usize;
    let mut quote = false;
    let mut escaped = false;
    let mut started = false;
    for ch in text.chars() {
        if quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                quote = false;
            }
            continue;
        }
        match ch {
            '"' => quote = true,
            '{' => opens += 1,
            '}' => {
                closes += 1;
                if !started {
                    leading += 1;
                }
            }
            _ => {}
        }
        started = true;
    }
    (opens, closes, leading)
}
