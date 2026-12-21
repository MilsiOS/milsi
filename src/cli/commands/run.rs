use std::io::{self, Write};
use std::process::ExitCode;

use crate::cli::arguments::RunArgs;
use crate::cli::status;
use crate::diagnostics::render_diagnostic;
use crate::runtime::Interpreter;

use super::common::{compile_or_report, failure, load_target};

pub fn execute(arguments: RunArgs) -> ExitCode {
    let target = match load_target(arguments.file.as_deref()) {
        Ok(target) => target,
        Err(code) => return code,
    };
    let started = status::start();
    let program = match compile_or_report(&target.source) {
        Ok(program) => program,
        Err(code) => return code,
    };

    if !arguments.quiet {
        status::status("Running", &target.label);
    }

    let stdout = io::stdout();
    let mut output = stdout.lock();
    let result = Interpreter::execute(&program, &mut output);
    let _ = output.flush();
    drop(output);

    match result {
        Ok(()) => {
            if !arguments.quiet {
                status::status("Finished", &status::elapsed(started));
            }
            ExitCode::SUCCESS
        }
        Err(diagnostic) => {
            eprintln!("{}", render_diagnostic(&diagnostic, Some(&target.source)));
            failure()
        }
    }
}
