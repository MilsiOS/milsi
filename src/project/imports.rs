use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostics::SourceFile;

const MAX_IMPORT_DEPTH: usize = 16;

pub fn expand_imports(source: &SourceFile) -> Result<SourceFile, String> {
    let base = source
        .path()
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut visited = Vec::new();
    let text = expand_text(source.text(), &base, 0, &mut visited)?;
    Ok(SourceFile::new(source.path(), text))
}

fn expand_text(
    text: &str,
    base: &Path,
    depth: usize,
    visited: &mut Vec<PathBuf>,
) -> Result<String, String> {
    if depth > MAX_IMPORT_DEPTH {
        return Err(format!(
            "imports are nested deeper than {MAX_IMPORT_DEPTH} levels"
        ));
    }
    let mut output = String::with_capacity(text.len());
    for line in text.lines() {
        let Some(target) = use_target(line) else {
            output.push_str(line);
            output.push('\n');
            continue;
        };
        let path = base.join(&target);
        let canonical = fs::canonicalize(&path)
            .map_err(|cause| format!("cannot import `{target}`: {cause}"))?;
        if visited.contains(&canonical) {
            return Err(format!("import cycle at `{target}`"));
        }
        let contents = fs::read_to_string(&canonical)
            .map_err(|cause| format!("cannot import `{target}`: {cause}"))?;
        visited.push(canonical.clone());
        let nested_base = canonical
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_default();
        output.push_str(&expand_text(&contents, &nested_base, depth + 1, visited)?);
        if !output.ends_with('\n') {
            output.push('\n');
        }
        visited.pop();
    }
    if !text.ends_with('\n') && output.ends_with('\n') {
        output.pop();
    }
    Ok(output)
}

fn use_target(line: &str) -> Option<String> {
    let trimmed = line.trim();
    let rest = trimmed
        .strip_prefix("use ")?
        .trim_end_matches(';')
        .trim_end();
    let target = rest.strip_prefix('"')?.strip_suffix('"')?;
    if target.is_empty() || target.contains('"') {
        return None;
    }
    Some(target.to_string())
}
