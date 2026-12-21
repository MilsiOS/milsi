use std::process::ExitCode;

use crate::cli::arguments::CheckArgs;
use crate::cli::status;
use crate::compiler::compile;

use super::common::{failure, load_target, report_diagnostics};

pub fn execute(arguments: CheckArgs) -> ExitCode {
    let target = match load_target(arguments.file.as_deref()) {
        Ok(target) => target,
        Err(code) => return code,
    };
    let started = status::start();
    status::status("Checking", &target.label);
    match compile(&target.source) {
        Ok(_) => {
            status::status(
                "Checked",
                &format!(
                    "{}: no errors found {}",
                    target.name,
                    status::elapsed(started)
                ),
            );
            ExitCode::SUCCESS
        }
        Err(diagnostics) => {
            report_diagnostics(&diagnostics, &target.source);
            failure()
        }
    }
}
