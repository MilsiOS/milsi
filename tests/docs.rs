use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use milsi::compiler::compile;
use milsi::diagnostics::{SourceFile, render_diagnostic};
use milsi::runtime::Interpreter;

const EXAMPLE_FILE: &str = "main.mls";

struct Example {
    source: String,
    output: Option<String>,
}

#[test]
fn documentation_examples_print_the_documented_output() {
    let mut checked = 0;
    let mut failures = Vec::new();
    for page in pages(&Path::new(env!("CARGO_MANIFEST_DIR")).join("docs")) {
        let text = fs::read_to_string(&page).unwrap();
        for example in examples(&text, page.parent().unwrap()) {
            checked += 1;
            if let Some(failure) = check(&example) {
                failures.push(format!("{}\n{failure}", page.display()));
            }
        }
    }

    assert!(checked > 0, "no examples were found in the documentation");
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

fn pages(directory: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if name != "node_modules" && !name.starts_with('.') {
                found.extend(pages(&path));
            }
        } else if name.ends_with(".md") {
            found.push(path);
        }
    }
    found
}

fn examples(text: &str, directory: &Path) -> Vec<Example> {
    let mut found: Vec<Example> = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if let Some(snippet) = line.strip_prefix("<<< ") {
            found.push(Example {
                source: fs::read_to_string(directory.join(snippet)).unwrap(),
                output: None,
            });
            continue;
        }
        let Some(language) = line.strip_prefix("```") else {
            continue;
        };
        let body = lines
            .by_ref()
            .take_while(|line| *line != "```")
            .map(|line| format!("{line}\n"))
            .collect();
        match language {
            "mls" => found.push(Example {
                source: body,
                output: None,
            }),
            "output" => found.last_mut().unwrap().output = Some(body),
            _ => {}
        }
    }
    found
}

fn check(example: &Example) -> Option<String> {
    let file = SourceFile::new(EXAMPLE_FILE, &example.source);
    let Some(expected) = &example.output else {
        let errors = compile(&file).err()?;
        return Some(format!("{}{errors:?}", example.source));
    };
    let actual = run(&file);
    (actual != *expected).then(|| {
        format!(
            "{}\nexpected:\n{expected}\nactual:\n{actual}",
            example.source
        )
    })
}

fn run(file: &SourceFile) -> String {
    let mut output = Vec::new();
    let diagnostics = match compile(file) {
        Ok(program) => {
            let input = Box::new(Cursor::new(Vec::new()));
            Interpreter::execute_with_input(&program, &mut output, input)
                .err()
                .into_iter()
                .collect()
        }
        Err(diagnostics) => diagnostics,
    };
    let errors: String = diagnostics
        .iter()
        .map(|diagnostic| format!("{}\n", render_diagnostic(diagnostic, Some(file))))
        .collect();
    String::from_utf8(output).unwrap() + &errors
}
