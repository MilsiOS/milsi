use std::fs;
use std::path::PathBuf;

use serde::Serialize;

use crate::diagnostics::SourceFile;

use super::workspace::{ENTRY_FILE, Project, ProjectError};

#[derive(Debug, Clone)]
pub struct BuildArtifact {
    pub directory: PathBuf,
    pub artifact_path: PathBuf,
    pub manifest_path: PathBuf,
    pub relative_artifact: String,
}

#[derive(Serialize)]
struct BuildManifest<'a> {
    name: &'a str,
    version: &'a str,
    edition: &'a str,
    entry: &'a str,
    artifact: &'a str,
}

pub fn build_project(
    project: &Project,
    source: &SourceFile,
) -> Result<BuildArtifact, ProjectError> {
    let directory = project.root().join("target").join("milsi");
    fs::create_dir_all(&directory).map_err(|error| ProjectError::Io {
        action: "create build directory",
        path: directory.clone(),
        source: error,
    })?;

    let artifact_name = format!("{}-{}.mls", project.name(), project.version());
    let relative_artifact = format!("target/milsi/{artifact_name}");
    let artifact_path = directory.join(&artifact_name);
    fs::write(&artifact_path, source.text()).map_err(|error| ProjectError::Io {
        action: "write build artifact",
        path: artifact_path.clone(),
        source: error,
    })?;

    let manifest = BuildManifest {
        name: project.name(),
        version: project.version(),
        edition: project.edition(),
        entry: ENTRY_FILE,
        artifact: &artifact_name,
    };
    let manifest_text = serde_yaml::to_string(&manifest).map_err(|error| ProjectError::Build {
        message: format!("failed to serialize build manifest: {error}"),
    })?;
    let manifest_path = directory.join("manifest.yaml");
    fs::write(&manifest_path, manifest_text).map_err(|error| ProjectError::Io {
        action: "write build manifest",
        path: manifest_path.clone(),
        source: error,
    })?;

    Ok(BuildArtifact {
        directory,
        artifact_path,
        manifest_path,
        relative_artifact,
    })
}
