use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::compiler::ast::Program;
use crate::compiler::compile;
use crate::diagnostics::{Diagnostic, SourceFile, render_diagnostic};
use crate::project::{ENTRY_FILE, Project, ProjectError, expand_imports};
use crate::ui::colors;
use crate::ui::output::Printer;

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
    let palette = colors::palette();
    eprintln!("{}", error.render());
    if let Some(help) = error.help() {
        eprintln!("   {} {}", palette.accent("= help:"), palette.text(&help));
    }
}

pub fn load_source(project: &Project) -> Result<SourceFile, ExitCode> {
    let path = project.entry_path();
    match fs::read_to_string(&path) {
        Ok(text) => Ok(SourceFile::new(ENTRY_FILE, text)),
        Err(error) => {
            let printer = Printer::new();
            printer.error(&format!(
                "failed to read entry file `{ENTRY_FILE}`: {error}"
            ));
            printer.help(&format!("a Milsi project must contain `{ENTRY_FILE}`"));
            Err(failure())
        }
    }
}

pub fn package_label(project: &Project) -> String {
    format!(
        "{} v{} ({})",
        project.name(),
        project.version(),
        display_path(project.root())
    )
}

fn display_path(path: &Path) -> String {
    let text = path.display().to_string();
    match text.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => text
            .strip_prefix(r"\\?\")
            .map(|rest| rest.to_string())
            .unwrap_or(text),
    }
}

pub struct SourceTarget {
    pub package: String,
    pub running: String,
    pub source: SourceFile,
}

pub fn load_target(file: Option<&Path>) -> Result<SourceTarget, ExitCode> {
    let Some(path) = file else {
        let project = load_project()?;
        let source = load_source(&project)?;
        return Ok(SourceTarget {
            package: package_label(&project),
            running: ENTRY_FILE.to_string(),
            source,
        });
    };

    match SourceFile::read(path) {
        Ok(source) => Ok(SourceTarget {
            package: format!("{} ({})", path.display(), display_path(&directory(path))),
            running: path.display().to_string(),
            source,
        }),
        Err(error) => {
            let printer = Printer::new();
            printer.error(&format!("failed to read `{}`: {error}", path.display()));
            printer.help("pass the path to an existing `.mls` file");
            Err(failure())
        }
    }
}

fn directory(path: &Path) -> PathBuf {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
        _ => env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    }
}

pub fn compile_or_report(source: &SourceFile) -> Result<(Program, SourceFile), ExitCode> {
    let source = match expand_imports(source) {
        Ok(source) => source,
        Err(message) => {
            let printer = Printer::new();
            printer.error(&message);
            printer.help("check the path in `use \"file.mls\"` and that the file exists");
            return Err(failure());
        }
    };
    match compile(&source) {
        Ok(program) => Ok((program, source)),
        Err(diagnostics) => {
            report_diagnostics(&diagnostics, &source);
            Err(failure())
        }
    }
}

pub fn report_diagnostics(diagnostics: &[Diagnostic], source: &SourceFile) {
    for diagnostic in diagnostics {
        eprintln!("{}", render_diagnostic(diagnostic, Some(source)));
    }
}
