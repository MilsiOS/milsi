use std::process::ExitCode;

use crate::compiler::compile;

use super::common::{failure, load_project, load_source, report_diagnostics};

pub fn execute() -> ExitCode {
    let project = match load_project() {
        Ok(project) => project,
        Err(code) => return code,
    };
    let source = match load_source(&project) {
        Ok(source) => source,
        Err(code) => return code,
    };
    eprintln!(
        "   Checking {} v{} (edition {})",
        project.name(),
        project.version(),
        project.edition()
    );
    match compile(&source) {
        Ok(_) => {
            eprintln!("    Checked {}: no errors found", project.name());
            ExitCode::SUCCESS
        }
        Err(diagnostics) => {
            report_diagnostics(&diagnostics, &source);
            failure()
        }
    }
}
