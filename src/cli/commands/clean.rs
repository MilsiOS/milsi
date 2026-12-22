use std::fs;
use std::process::ExitCode;

use crate::cli::status;
use crate::ui::output::Printer;

use super::common::{failure, load_project};

pub fn execute() -> ExitCode {
    let project = match load_project() {
        Ok(project) => project,
        Err(code) => return code,
    };
    let directory = project.root().join("target");
    if !directory.is_dir() {
        status::note("nothing to clean, `target` does not exist");
        return ExitCode::SUCCESS;
    }
    if let Err(error) = fs::remove_dir_all(&directory) {
        Printer::new().error(&format!("failed to remove `target`: {error}"));
        return failure();
    }
    status::status("Removed", "target");
    ExitCode::SUCCESS
}
