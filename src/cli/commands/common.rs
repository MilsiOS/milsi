use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::compiler::ast::Program;
use crate::compiler::compile;
use crate::diagnostics::{Diagnostic, SourceFile, render_diagnostic};
use crate::project::{ENTRY_FILE, Project, ProjectError};

pub const FAILURE_EXIT_CODE: u8 = 1;

pub fn failure() -> ExitCode {
    ExitCode::from(FAILURE_EXIT_CODE)
}

pub fn load_project() -> Result<Project, ExitCode> {
    let start = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    Project::discover(&start).map_err(|error| {
        report_project_error(&error);
        failure()
    })
}

pub fn report_project_error(error: &ProjectError) {
    eprintln!("{}", error.render());
    if let Some(help) = error.help() {
        eprintln!("   = help: {help}");
    }
}

pub fn load_source(project: &Project) -> Result<SourceFile, ExitCode> {
    let path = project.entry_path();
    match fs::read_to_string(&path) {
        Ok(text) => Ok(SourceFile::new(ENTRY_FILE, text)),
        Err(error) => {
            eprintln!("error: failed to read entry file `{ENTRY_FILE}`: {error}");
            eprintln!("   = help: a Milsi project must contain `{ENTRY_FILE}`");
            Err(failure())
        }
    }
}

pub struct SourceTarget {
    pub name: String,
    pub label: String,
    pub source: SourceFile,
}

pub fn load_target(file: Option<&Path>) -> Result<SourceTarget, ExitCode> {
    let Some(path) = file else {
        let project = load_project()?;
        let source = load_source(&project)?;
        return Ok(SourceTarget {
            name: project.name().to_string(),
            label: format!(
                "{} v{} (edition {})",
                project.name(),
                project.version(),
                project.edition()
            ),
            source,
        });
    };

    match SourceFile::read(path) {
        Ok(source) => Ok(SourceTarget {
            name: path.display().to_string(),
            label: path.display().to_string(),
            source,
        }),
        Err(error) => {
            eprintln!("error: failed to read `{}`: {error}", path.display());
            eprintln!("   = help: pass the path to an existing `.mls` file");
            Err(failure())
        }
    }
}

pub fn compile_or_report(source: &SourceFile) -> Result<Program, ExitCode> {
    match compile(source) {
        Ok(program) => Ok(program),
        Err(diagnostics) => {
            report_diagnostics(&diagnostics, source);
            Err(failure())
        }
    }
}

pub fn report_diagnostics(diagnostics: &[Diagnostic], source: &SourceFile) {
    for diagnostic in diagnostics {
        eprintln!("{}", render_diagnostic(diagnostic, Some(source)));
    }
}
