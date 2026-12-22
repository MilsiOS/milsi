use crate::ui::colors::{self, Palette};

use super::diagnostic::Diagnostic;
use super::source::SourceFile;

pub fn render_diagnostic(diagnostic: &Diagnostic, source: Option<&SourceFile>) -> String {
    let palette = colors::palette();
    let mut output = String::new();
    output.push_str(&palette.error("error:"));
    output.push(' ');
    output.push_str(&palette.text(&diagnostic.message));

    let Some(source) = source else {
        append_help(&mut output, palette, diagnostic, "   ");
        return output;
    };
    let Some(span) = diagnostic.span else {
        append_help(&mut output, palette, diagnostic, "   ");
        return output;
    };
    if source.is_empty() {
        append_help(&mut output, palette, diagnostic, "   ");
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
        palette.dim("-->"),
        palette.text(&location)
    ));
    output.push_str(&format!("{gutter_padding} {}\n", palette.dim("|")));
    output.push_str(&format!(
        "{} {} {}\n",
        palette.dim(&line_number),
        palette.dim("|"),
        palette.text(line_text)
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
        palette.dim("|"),
        palette.error(&"^".repeat(underline_width))
    );
    if let Some(label) = &diagnostic.label {
        underline.push(' ');
        underline.push_str(&palette.dim(label));
    }
    output.push_str(&underline);

    if diagnostic.help.is_some() {
        output.push('\n');
        output.push_str(&format!("{gutter_padding} {}", palette.dim("|")));
        append_help(&mut output, palette, diagnostic, &gutter_padding);
    }
    output
}

fn append_help(output: &mut String, palette: Palette, diagnostic: &Diagnostic, gutter: &str) {
    if let Some(help) = &diagnostic.help {
        output.push('\n');
        output.push_str(gutter);
        output.push_str(&palette.accent("= help:"));
        output.push(' ');
        output.push_str(&palette.text(help));
    }
}

fn underline_prefix(line_text: &str, count: usize) -> String {
    line_text
        .chars()
        .take(count)
        .map(|ch| if ch == '\t' { '\t' } else { ' ' })
        .collect()
}
