#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use milsi::compiler::ast::Program;
use milsi::compiler::compile;
use milsi::diagnostics::{Diagnostic, SourceFile, render_diagnostic};
use milsi::runtime::Interpreter;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

pub struct TempDir {
    path: PathBuf,
}

impl TempDir {
    pub fn new(label: &str) -> Self {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "milsi-test-{}-{}-{}",
            std::process::id(),
            label,
            id
        ));
        fs::create_dir_all(&path).expect("temp directory must be created");
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub fn compile_source(source: &str) -> Result<Program, Vec<Diagnostic>> {
    let file = SourceFile::new("test.mls", source);
    compile(&file)
}

pub fn run(source: &str) -> Result<String, Vec<Diagnostic>> {
    let program = compile_source(source)?;
    let mut output = Vec::new();
    Interpreter::execute(&program, &mut output).map_err(|diagnostic| vec![diagnostic])?;
    Ok(String::from_utf8(output).expect("program output must be valid UTF-8"))
}

pub fn compile_errors(source: &str) -> Vec<Diagnostic> {
    let file = SourceFile::new("test.mls", source);
    match compile(&file) {
        Ok(_) => panic!("expected compilation to fail for source:\n{source}"),
        Err(diagnostics) => diagnostics,
    }
}

pub fn runtime_error(source: &str) -> Diagnostic {
    let program = compile_source(source).unwrap_or_else(|diagnostics| {
        panic!("expected source to compile, got: {diagnostics:?}\n{source}")
    });
    let mut output = Vec::new();
    match Interpreter::execute(&program, &mut output) {
        Ok(()) => panic!("expected a runtime error for source:\n{source}"),
        Err(diagnostic) => diagnostic,
    }
}

pub fn render(path: &str, source: &str, diagnostic: &Diagnostic) -> String {
    let file = SourceFile::new(path, source);
    render_diagnostic(diagnostic, Some(&file))
}
