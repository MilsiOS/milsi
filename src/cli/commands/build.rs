use std::process::ExitCode;

use crate::project::build_project;

use super::common::{compile_or_report, failure, load_project, load_source, report_project_error};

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
        "   Building {} v{} (edition {})",
        project.name(),
        project.version(),
        project.edition()
    );
    if let Err(code) = compile_or_report(&source) {
        return code;
    }
    match build_project(&project, &source) {
        Ok(artifact) => {
            eprintln!("    Built {}", artifact.relative_artifact);
            eprintln!("    Manifest target/milsi/manifest.yaml");
            ExitCode::SUCCESS
        }
        Err(error) => {
            report_project_error(&error);
            failure()
        }
    }
}
