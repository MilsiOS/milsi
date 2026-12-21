use std::path::Path;
use std::process::ExitCode;

use crate::cli::arguments::NewArgs;
use crate::cli::status;
use crate::project::create_project;

use super::common::{failure, report_project_error};

pub fn execute(arguments: NewArgs) -> ExitCode {
    match create_project(&arguments.path, &arguments.edition) {
        Ok(_) => {
            status::status(
                "Creating",
                &format!(
                    "binary (application) `{}` package",
                    project_name(&arguments.path)
                ),
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            report_project_error(&error);
            failure()
        }
    }
}

fn project_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}
