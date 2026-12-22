use std::process::ExitCode;

use crate::cli::arguments::CheckArgs;
use crate::cli::status;

use super::common::{compile_or_report, load_target};

pub fn execute(arguments: CheckArgs) -> ExitCode {
    let target = match load_target(arguments.file.as_deref()) {
        Ok(target) => target,
        Err(code) => return code,
    };
    let started = status::start();
    status::checking(&target.package);
    match compile_or_report(&target.source) {
        Ok(_) => {
            status::finished(started);
            ExitCode::SUCCESS
        }
        Err(code) => code,
    }
}
