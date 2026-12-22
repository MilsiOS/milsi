use crate::style::{self, DIM, GRAY, ORANGE, RED};

use super::diagnostic::Diagnostic;
use super::source::SourceFile;

pub fn render_diagnostic(diagnostic: &Diagnostic, source: Option<&SourceFile>) -> String {
    let mut output = String::new();
    output.push_str(&style::paint("error:", RED));
    output.push(' ');
    output.push_str(&style::paint(&diagnostic.message, GRAY));

    let Some(source) = source else {
        append_help(&mut output, diagnostic, "   ");
        return output;
    };
    let Some(span) = diagnostic.span else {
        append_help(&mut output, diagnostic, "   ");
        return output;
    };
    if source.is_empty() {
        append_help(&mut output, diagnostic, "   ");
        return output;
    }

    let start = source.line_col(span.start);
    let end = source.line_col(span.end.max(span.start));
    let line_text = source.line_text(start.line);
    let line_number = start.line.to_string();
    let gutter_width = line_number.len();
    let gutter_padding = " ".repeat(gutter_width);

    let location = format!(
        "{}:{}:{}",
        source.path().display(),
        start.line,
        start.column
    );
    output.push('\n');
    output.push_str(&format!(
        "{gutter_padding}{} {}\n",
        style::paint("-->", DIM),
        style::paint(&location, GRAY)
    ));
    output.push_str(&format!("{gutter_padding} {}\n", style::paint("|", DIM)));
    output.push_str(&format!(
        "{} {} {}\n",
        style::paint(&line_number, DIM),
        style::paint("|", DIM),
        style::paint(line_text, GRAY)
    ));

    let underline_offset = underline_prefix(line_text, start.column.saturating_sub(1));
    let underline_width = if end.line == start.line {
        end.column.saturating_sub(start.column).max(1)
    } else {
        line_text
            .chars()
            .count()
            .saturating_sub(start.column.saturating_sub(1))
            .max(1)
    };
    let mut underline = format!(
        "{gutter_padding} {} {underline_offset}{}",
        style::paint("|", DIM),
        style::paint(&"^".repeat(underline_width), RED)
    );
    if let Some(label) = &diagnostic.label {
        underline.push(' ');
        underline.push_str(&style::paint(label, DIM));
    }
    output.push_str(&underline);

    if diagnostic.help.is_some() {
        output.push('\n');
        output.push_str(&format!("{gutter_padding} {}", style::paint("|", DIM)));
        append_help(&mut output, diagnostic, &gutter_padding);
    }
    output
}

fn append_help(output: &mut String, diagnostic: &Diagnostic, gutter_padding: &str) {
    if let Some(help) = &diagnostic.help {
        output.push('\n');
        output.push_str(gutter_padding);
        output.push_str(&style::paint("= help:", ORANGE));
        output.push(' ');
        output.push_str(&style::paint(help, GRAY));
    }
}

fn underline_prefix(line_text: &str, count: usize) -> String {
    line_text
        .chars()
        .take(count)
        .map(|ch| if ch == '\t' { '\t' } else { ' ' })
        .collect()
}
