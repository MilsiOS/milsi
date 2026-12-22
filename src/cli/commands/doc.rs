use std::fs;
use std::process::ExitCode;

use crate::cli::status;
use crate::compiler::ast::Program;
use crate::project::Project;
use crate::standard::builtins::BUILTINS;
use crate::ui::output::Printer;

use super::common::{compile_or_report, failure, load_project, load_source};

pub fn execute() -> ExitCode {
    let project = match load_project() {
        Ok(project) => project,
        Err(code) => return code,
    };
    let source = match load_source(&project) {
        Ok(source) => source,
        Err(code) => return code,
    };
    let program = match compile_or_report(&source) {
        Ok((program, _)) => program,
        Err(code) => return code,
    };

    let directory = project.root().join("target").join("doc");
    if let Err(error) = fs::create_dir_all(&directory) {
        Printer::new().error(&format!("failed to create `target/doc`: {error}"));
        return failure();
    }
    let index_path = directory.join("index.html");
    let document = render_document(&project, &program);
    if let Err(error) = fs::write(&index_path, document) {
        Printer::new().error(&format!("failed to write `target/doc/index.html`: {error}"));
        return failure();
    }
    status::generated("target/doc/index.html");
    ExitCode::SUCCESS
}

fn render_document(project: &Project, program: &Program) -> String {
    let mut functions = String::new();
    for function in program.functions() {
        let params = function
            .params
            .iter()
            .map(|parameter| escape(&parameter.name))
            .collect::<Vec<_>>()
            .join(", ");
        functions.push_str(&format!(
            "    <li><code>{}({})</code></li>\n",
            escape(&function.name),
            params
        ));
    }
    if functions.is_empty() {
        functions.push_str("    <li>This project defines no functions.</li>\n");
    }

    let mut builtins = String::new();
    for builtin in BUILTINS {
        builtins.push_str(&format!(
            "    <li><code>{}</code></li>\n",
            escape(builtin.name)
        ));
    }

    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  <title>{} v{} documentation</title>\n  <style>body{{font-family:system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;line-height:1.6}}code{{background:#f2f2f2;padding:.1rem .3rem;border-radius:.2rem}}</style>\n</head>\n<body>\n  <h1>{} v{}</h1>\n  <p>Edition {}. Entry file <code>src/main.mls</code>.</p>\n  <h2>Functions</h2>\n  <ul>\n{}  </ul>\n  <h2>Builtin functions</h2>\n  <ul>\n{}  </ul>\n</body>\n</html>\n",
        escape(project.name()),
        escape(project.version()),
        escape(project.name()),
        escape(project.version()),
        escape(project.edition()),
        functions,
        builtins
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
