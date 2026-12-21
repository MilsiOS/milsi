use std::fs;
use std::path::{Path, PathBuf};

use super::config::{DEFAULT_VERSION, MANIFEST_FILE, validate_edition, validate_project_name};
use super::workspace::ProjectError;

const STARTER_PROGRAM: &str =
    "fn main() {\n    let name = \"Milsi\"\n    print(\"Hello, {}!\", name)\n}\n";
const STARTER_GITIGNORE: &str = "/target\n";

pub fn create_project(destination: &Path, edition: &str) -> Result<PathBuf, ProjectError> {
    if let Err(reason) = validate_edition(edition) {
        return Err(ProjectError::UnsupportedEdition {
            edition: edition.to_string(),
            reason,
        });
    }
    let name = destination
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| ProjectError::InvalidName {
            name: destination.display().to_string(),
            reason: "the destination must end with a project directory name".to_string(),
        })?
        .to_string();
    if let Err(reason) = validate_project_name(&name) {
        return Err(ProjectError::InvalidName { name, reason });
    }
    if destination.exists() {
        return Err(ProjectError::AlreadyExists {
            path: destination.to_path_buf(),
        });
    }

    let result = write_project(destination, &name, edition);
    if result.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    result?;
    Ok(destination.to_path_buf())
}

fn write_project(destination: &Path, name: &str, edition: &str) -> Result<(), ProjectError> {
    let source_directory = destination.join("src");
    fs::create_dir_all(&source_directory).map_err(|source| ProjectError::Io {
        action: "create project directory",
        path: source_directory.clone(),
        source,
    })?;

    let manifest = format!(
        "project:\n  name: \"{name}\"\n  version: \"{DEFAULT_VERSION}\"\n  edition: \"{edition}\"\n\ndependencies: {{}}\n"
    );
    write_file(
        &destination.join(MANIFEST_FILE),
        &manifest,
        "write manifest",
    )?;
    write_file(
        &destination.join("src").join("main.mls"),
        STARTER_PROGRAM,
        "write starter program",
    )?;
    write_file(
        &destination.join(".gitignore"),
        STARTER_GITIGNORE,
        "write .gitignore",
    )?;
    Ok(())
}

fn write_file(path: &Path, content: &str, action: &'static str) -> Result<(), ProjectError> {
    fs::write(path, content).map_err(|source| ProjectError::Io {
        action,
        path: path.to_path_buf(),
        source,
    })
}
