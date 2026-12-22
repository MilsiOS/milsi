use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::ui::colors;

use super::config::{ConfigError, MANIFEST_FILE, ProjectConfig, ProjectInfo, parse_config};

pub use crate::config::data::ENTRY_FILE;

#[derive(Debug, Clone)]
pub struct Project {
    root: PathBuf,
    manifest_path: PathBuf,
    config: ProjectConfig,
}

impl Project {
    pub fn discover(start: &Path) -> Result<Self, ProjectError> {
        let absolute = fs::canonicalize(start).map_err(|source| ProjectError::Io {
            action: "resolve path",
            path: start.to_path_buf(),
            source,
        })?;
        let mut directory = if absolute.is_file() {
            absolute
                .parent()
                .map(Path::to_path_buf)
                .unwrap_or_else(|| absolute.clone())
        } else {
            absolute
        };
        loop {
            let manifest_path = directory.join(MANIFEST_FILE);
            if manifest_path.is_file() {
                let text =
                    fs::read_to_string(&manifest_path).map_err(|source| ProjectError::Io {
                        action: "read manifest",
                        path: manifest_path.clone(),
                        source,
                    })?;
                let config = parse_config(MANIFEST_FILE, &text).map_err(ProjectError::Config)?;
                return Ok(Self {
                    root: directory,
                    manifest_path,
                    config,
                });
            }
            if !directory.pop() {
                return Err(ProjectError::NotFound {
                    start: start.to_path_buf(),
                });
            }
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    pub fn config(&self) -> &ProjectConfig {
        &self.config
    }

    pub fn info(&self) -> &ProjectInfo {
        &self.config.project
    }

    pub fn name(&self) -> &str {
        &self.config.project.name
    }

    pub fn version(&self) -> &str {
        &self.config.project.version
    }

    pub fn edition(&self) -> &str {
        &self.config.project.edition
    }

    pub fn entry_path(&self) -> PathBuf {
        self.root.join(ENTRY_FILE)
    }
}

#[derive(Debug)]
pub enum ProjectError {
    NotFound {
        start: PathBuf,
    },
    Config(ConfigError),
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    AlreadyExists {
        path: PathBuf,
    },
    InvalidName {
        name: String,
        reason: String,
    },
    UnsupportedEdition {
        edition: String,
        reason: String,
    },
    Build {
        message: String,
    },
}

impl ProjectError {
    pub fn help(&self) -> Option<String> {
        match self {
            ProjectError::NotFound { .. } => {
                Some("run `milsi new <name>` to create a project, or move into an existing project".to_string())
            }
            ProjectError::AlreadyExists { .. } => {
                Some("choose a different name or remove the existing directory".to_string())
            }
            ProjectError::InvalidName { .. } => {
                Some("use a name that starts with an ASCII letter or `_` and contains only letters, digits, `_` and `-`".to_string())
            }
            ProjectError::UnsupportedEdition { .. } => {
                Some("use a supported edition, for example `milsi new project --edition 2026`".to_string())
            }
            ProjectError::Config(_) | ProjectError::Io { .. } | ProjectError::Build { .. } => None,
        }
    }

    pub fn render(&self) -> String {
        match self {
            ProjectError::Config(error) => error.render(),
            other => format!("{} {other}", colors::palette().error("error:")),
        }
    }
}

impl fmt::Display for ProjectError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProjectError::NotFound { start } => write!(
                formatter,
                "could not find `{MANIFEST_FILE}` in `{}` or any parent directory",
                start.display()
            ),
            ProjectError::Config(error) => formatter.write_str(error.message()),
            ProjectError::Io {
                action,
                path,
                source,
            } => {
                write!(
                    formatter,
                    "failed to {action} `{}`: {source}",
                    path.display()
                )
            }
            ProjectError::AlreadyExists { path } => {
                write!(formatter, "destination `{}` already exists", path.display())
            }
            ProjectError::InvalidName { name, reason } => {
                write!(formatter, "invalid project name `{name}`: {reason}")
            }
            ProjectError::UnsupportedEdition { edition, reason } => {
                write!(formatter, "unsupported edition `{edition}`: {reason}")
            }
            ProjectError::Build { message } => formatter.write_str(message),
        }
    }
}
