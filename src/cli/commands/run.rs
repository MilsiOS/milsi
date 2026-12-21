use std::io::{self, Write};
use std::process::ExitCode;

use crate::cli::arguments::RunArgs;
use crate::diagnostics::render_diagnostic;
use crate::runtime::Interpreter;

use super::common::{compile_or_report, failure, load_project, load_source};

pub fn execute(arguments: RunArgs) -> ExitCode {
    let project = match load_project() {
        Ok(project) => project,
        Err(code) => return code,
    };
    let source = match load_source(&project) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let program = match compile_or_report(&source) {
        Ok(program) => program,
        Err(code) => return code,
    };

    if !arguments.quiet {
        eprintln!(
            "     Running {} v{} (edition {})",
            project.name(),
            project.version(),
            project.edition()
        );
    }

    let stdout = io::stdout();
    let mut output = stdout.lock();
    let result = Interpreter::execute(&program, &mut output);
    let _ = output.flush();
    drop(output);

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(diagnostic) => {
            eprintln!("{}", render_diagnostic(&diagnostic, Some(&source)));
            failure()
        }
    }
}
