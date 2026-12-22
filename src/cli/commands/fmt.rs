use std::fs;
use std::process::ExitCode;

use crate::cli::status;
use crate::formatter::format_source;
use crate::project::ENTRY_FILE;
use crate::ui::output::Printer;

use super::common::{failure, load_project, load_source};

pub fn execute() -> ExitCode {
    let project = match load_project() {
        Ok(project) => project,
        Err(code) => return code,
    };
    let source = match load_source(&project) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let formatted = format_source(source.text());
    if formatted == source.text() {
        status::status("Formatted", &format!("{ENTRY_FILE} (already formatted)"));
        return ExitCode::SUCCESS;
    }
    if let Err(error) = fs::write(project.entry_path(), &formatted) {
        Printer::new().error(&format!("failed to write `{ENTRY_FILE}`: {error}"));
        return failure();
    }
    status::status("Formatted", ENTRY_FILE);
    ExitCode::SUCCESS
}
