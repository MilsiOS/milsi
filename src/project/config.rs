use std::collections::BTreeMap;

use serde::Deserialize;

use crate::diagnostics::{Diagnostic, SourceFile, render_diagnostic};

pub const MANIFEST_FILE: &str = "milsi.yaml";
pub const DEFAULT_VERSION: &str = "0.2.0";
pub const DEFAULT_EDITION: &str = "2026";
pub const SUPPORTED_EDITIONS: &[&str] = &["2026"];

#[derive(Debug, Clone, PartialEq)]
pub struct ProjectConfig {
    pub project: ProjectInfo,
    pub dependencies: BTreeMap<String, serde_yaml::Value>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectInfo {
    pub name: String,
    pub version: String,
    pub edition: String,
}

#[derive(Debug, Clone)]
pub struct ConfigError {
    inner: Box<ConfigErrorData>,
}

#[derive(Debug, Clone)]
struct ConfigErrorData {
    diagnostic: Diagnostic,
    source: SourceFile,
}

impl ConfigError {
    fn new(source: SourceFile, diagnostic: Diagnostic) -> Self {
        Self {
            inner: Box::new(ConfigErrorData { diagnostic, source }),
        }
    }

    pub fn render(&self) -> String {
        render_diagnostic(&self.inner.diagnostic, Some(&self.inner.source))
    }

    pub fn message(&self) -> &str {
        &self.inner.diagnostic.message
    }
}

#[derive(Debug, Deserialize)]
struct RawConfig {
    project: Option<RawProject>,
    #[serde(default)]
    dependencies: BTreeMap<String, serde_yaml::Value>,
}

#[derive(Debug, Deserialize)]
struct RawProject {
    name: Option<String>,
    version: Option<String>,
    edition: Option<String>,
}

pub fn parse_config(
    path: impl Into<std::path::PathBuf>,
    text: &str,
) -> Result<ProjectConfig, ConfigError> {
    let source = SourceFile::new(path, text);
    let raw: RawConfig =
        serde_yaml::from_str(source.text()).map_err(|error| yaml_error(&source, error))?;
    validate_config(source, raw)
}

pub fn validate_edition(edition: &str) -> Result<(), String> {
    if SUPPORTED_EDITIONS.contains(&edition) {
        Ok(())
    } else {
        Err(format!(
            "unsupported edition `{edition}`; supported editions: {}",
            SUPPORTED_EDITIONS.join(", ")
        ))
    }
}

pub fn validate_project_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("project name cannot be empty".to_string());
    }
    let mut chars = name.chars();
    let first = chars.next().unwrap_or('\0');
    if !(first.is_ascii_alphabetic() || first == '_') {
        return Err("project name must start with an ASCII letter or `_`".to_string());
    }
    if !chars.all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-')) {
        return Err("project name may contain only ASCII letters, digits, `_` and `-`".to_string());
    }
    Ok(())
}

pub fn validate_version(version: &str) -> Result<(), String> {
    let core_end = version.find(['-', '+']).unwrap_or(version.len());
    let core = &version[..core_end];
    let suffix = &version[core_end..];
    let valid_core = {
        let parts: Vec<&str> = core.split('.').collect();
        parts.len() == 3
            && parts.iter().all(|part| {
                !part.is_empty()
                    && part.chars().all(|ch| ch.is_ascii_digit())
                    && (part.len() == 1 || !part.starts_with('0'))
                    && part.parse::<u64>().is_ok()
            })
    };
    let valid_suffix = suffix.is_empty()
        || (suffix.len() > 1
            && suffix[1..]
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '+'))
            && suffix[1..].chars().any(|ch| ch.is_ascii_alphanumeric()));
    if valid_core && valid_suffix {
        Ok(())
    } else {
        Err(format!(
            "invalid project version `{version}`; use semantic versioning such as `0.1.0`"
        ))
    }
}

fn yaml_error(source: &SourceFile, error: serde_yaml::Error) -> ConfigError {
    let raw_message = error.to_string();
    let message = raw_message
        .split(" at line ")
        .next()
        .unwrap_or(&raw_message)
        .trim()
        .to_string();
    let diagnostic = if let Some(location) = error.location() {
        if let Some(span) = source.span_at(location.line(), location.column()) {
            Diagnostic::new(format!("invalid milsi.yaml: {message}"), span)
                .with_label("invalid YAML syntax or value type")
                .with_help("check indentation, quotes and field types")
        } else {
            Diagnostic::without_span(format!("invalid milsi.yaml: {message}"))
                .with_help("check indentation, quotes and field types")
        }
    } else {
        Diagnostic::without_span(format!("invalid milsi.yaml: {message}"))
            .with_help("check indentation, quotes and field types")
    };
    ConfigError::new(source.clone(), diagnostic)
}

fn validate_config(source: SourceFile, raw: RawConfig) -> Result<ProjectConfig, ConfigError> {
    let Some(raw_project) = raw.project else {
        return Err(missing_project(&source));
    };

    let name = raw_project
        .name
        .ok_or_else(|| missing_field(&source, "project.name", "name: \"my_project\""))?;
    let version = raw_project
        .version
        .ok_or_else(|| missing_field(&source, "project.version", "version: \"0.1.0\""))?;
    let edition = raw_project
        .edition
        .ok_or_else(|| missing_field(&source, "project.edition", "edition: \"2026\""))?;

    if let Err(reason) = validate_project_name(&name) {
        return Err(field_error(
            &source,
            "project",
            "name",
            format!("invalid project name `{name}`: {reason}"),
            "use a name such as `my_project` or `hello-world`",
        ));
    }
    if let Err(reason) = validate_version(&version) {
        return Err(field_error(
            &source,
            "project",
            "version",
            reason,
            "set `project.version` to a semantic version such as `0.1.0`",
        ));
    }
    if validate_edition(&edition).is_err() {
        return Err(field_error(
            &source,
            "project",
            "edition",
            format!("unsupported edition `{edition}`"),
            format!(
                "use one of the supported editions: {}",
                SUPPORTED_EDITIONS.join(", ")
            ),
        ));
    }
    for dependency in raw.dependencies.keys() {
        if dependency.trim().is_empty() {
            return Err(field_error(
                &source,
                "",
                "dependencies",
                "dependency name cannot be empty".to_string(),
                "use a non-empty dependency name",
            ));
        }
    }

    Ok(ProjectConfig {
        project: ProjectInfo {
            name,
            version,
            edition,
        },
        dependencies: raw.dependencies,
    })
}

fn missing_project(source: &SourceFile) -> ConfigError {
    let diagnostic = Diagnostic::without_span("missing required section `project` in milsi.yaml")
        .with_label("required section is missing")
        .with_help(
            "add `project` with `name`, `version` and `edition`, then set `dependencies: {}`",
        );
    ConfigError::new(source.clone(), diagnostic)
}

fn missing_field(source: &SourceFile, field: &str, example: &str) -> ConfigError {
    let span = find_key_line(source.text(), "project").and_then(|line| source.span_of_line(line));
    let message = format!("missing required field `{field}` in milsi.yaml");
    let diagnostic = match span {
        Some(span) => Diagnostic::new(message, span)
            .with_label("`project` section is missing a required field")
            .with_help(format!("add `{example}` under `project`")),
        None => Diagnostic::without_span(message)
            .with_label("required field is missing")
            .with_help(format!("add `{example}` under `project`")),
    };
    ConfigError::new(source.clone(), diagnostic)
}

fn field_error(
    source: &SourceFile,
    section: &str,
    field: &str,
    message: String,
    help: impl Into<String>,
) -> ConfigError {
    let line = if section.is_empty() {
        find_key_line(source.text(), field)
    } else {
        find_nested_key_line(source.text(), section, field)
            .or_else(|| find_key_line(source.text(), section))
    };
    let diagnostic = match line.and_then(|line| source.span_of_line(line)) {
        Some(span) => Diagnostic::new(message, span),
        None => Diagnostic::without_span(message),
    }
    .with_label("invalid configuration value")
    .with_help(help);
    ConfigError::new(source.clone(), diagnostic)
}

fn find_key_line(text: &str, key: &str) -> Option<usize> {
    let prefix = format!("{key}:");
    text.lines()
        .position(|line| {
            let trimmed = line.trim_start();
            !trimmed.starts_with('#') && trimmed.starts_with(&prefix)
        })
        .map(|index| index + 1)
}

fn find_nested_key_line(text: &str, section: &str, key: &str) -> Option<usize> {
    let section_prefix = format!("{section}:");
    let key_prefix = format!("{key}:");
    let mut inside = false;
    let mut section_indent = 0;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - trimmed.len();
        if !inside {
            if trimmed.starts_with(&section_prefix) {
                inside = true;
                section_indent = indent;
            }
            continue;
        }
        if indent <= section_indent {
            break;
        }
        if trimmed.starts_with(&key_prefix) {
            return Some(index + 1);
        }
    }
    None
}
