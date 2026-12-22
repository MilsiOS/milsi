mod common;

use std::fs;

use common::TempDir;
use milsi::compiler::compile;
use milsi::config::data::VERSION;
use milsi::diagnostics::SourceFile;
use milsi::project::{
    Project, ProjectError, build_project, create_project, parse_config, validate_edition,
    validate_project_name, validate_version,
};

const VALID_CONFIG: &str = r#"
project:
  name: "Milsi"
  version: "0.1.0"
  edition: "2026"

dependencies: {}
"#;

#[test]
fn parses_valid_config() {
    let config = parse_config("milsi.yaml", VALID_CONFIG).unwrap();
    assert_eq!(config.project.name, "Milsi");
    assert_eq!(config.project.version, "0.1.0");
    assert_eq!(config.project.edition, "2026");
    assert!(config.dependencies.is_empty());
}

#[test]
fn accepts_utf8_byte_order_mark_in_config() {
    let text = format!("\u{feff}{VALID_CONFIG}");
    let config = parse_config("milsi.yaml", &text).unwrap();
    assert_eq!(config.project.name, "Milsi");
}

#[test]
fn accepts_dependencies_and_future_fields() {
    let text = r#"
project:
  name: "demo_app"
  version: "1.2.3-beta.1"
  edition: "2026"
  future_setting: true

dependencies:
  helper: "0.1.0"
  advanced:
    path: "../advanced"

future_section:
  enabled: true
"#;
    let config = parse_config("milsi.yaml", text).unwrap();
    assert_eq!(config.project.name, "demo_app");
    assert_eq!(config.project.version, "1.2.3-beta.1");
    assert_eq!(config.dependencies.len(), 2);
    assert_eq!(config.dependencies["helper"].as_str(), Some("0.1.0"));
    assert!(config.dependencies["advanced"].is_mapping());
}

#[test]
fn reports_missing_sections_and_fields() {
    let missing_project = parse_config("milsi.yaml", "dependencies: {}\n").unwrap_err();
    assert!(
        missing_project
            .message()
            .contains("missing required section `project`")
    );
    let rendered = missing_project.render();
    assert!(rendered.contains("error: missing required section `project` in milsi.yaml"));
    assert!(rendered.contains("= help:"));

    for (text, field) in [
        (
            "project:\n  version: \"0.1.0\"\n  edition: \"2026\"\n",
            "project.name",
        ),
        (
            "project:\n  name: \"demo\"\n  edition: \"2026\"\n",
            "project.version",
        ),
        (
            "project:\n  name: \"demo\"\n  version: \"0.1.0\"\n",
            "project.edition",
        ),
    ] {
        let error = parse_config("milsi.yaml", text).unwrap_err();
        assert!(
            error
                .message()
                .contains(&format!("missing required field `{field}`")),
            "{}",
            error.message()
        );
        let rendered = error.render();
        assert!(rendered.contains("--> milsi.yaml:"), "{rendered}");
        assert!(rendered.contains("= help:"), "{rendered}");
    }
}

#[test]
fn rejects_invalid_config_values_with_locations() {
    let invalid_name = parse_config(
        "milsi.yaml",
        "project:\n  name: \"bad name!\"\n  version: \"0.1.0\"\n  edition: \"2026\"\n",
    )
    .unwrap_err();
    assert!(
        invalid_name
            .message()
            .contains("invalid project name `bad name!`")
    );
    let rendered = invalid_name.render();
    assert!(rendered.contains("--> milsi.yaml:2:3"), "{rendered}");
    assert!(rendered.contains("2 |   name: \"bad name!\""), "{rendered}");

    let invalid_version = parse_config(
        "milsi.yaml",
        "project:\n  name: \"demo\"\n  version: \"1.0\"\n  edition: \"2026\"\n",
    )
    .unwrap_err();
    assert!(
        invalid_version
            .message()
            .contains("invalid project version `1.0`")
    );

    let invalid_edition = parse_config(
        "milsi.yaml",
        "project:\n  name: \"demo\"\n  version: \"0.1.0\"\n  edition: \"2025\"\n",
    )
    .unwrap_err();
    assert!(
        invalid_edition
            .message()
            .contains("unsupported edition `2025`")
    );
    assert!(
        invalid_edition
            .render()
            .contains("supported editions: 2026")
    );
}

#[test]
fn reports_yaml_syntax_and_type_errors_clearly() {
    let syntax = parse_config("milsi.yaml", "project: @invalid\n").unwrap_err();
    let rendered = syntax.render();
    assert!(
        rendered.contains("error: invalid milsi.yaml:"),
        "{rendered}"
    );
    assert!(rendered.contains("--> milsi.yaml:1:"), "{rendered}");

    let wrong_type = parse_config(
        "milsi.yaml",
        "project:\n  name: [\"demo\"]\n  version: \"0.1.0\"\n  edition: \"2026\"\n",
    )
    .unwrap_err();
    let rendered = wrong_type.render();
    assert!(
        rendered.contains("invalid milsi.yaml: project.name: invalid type: sequence"),
        "{rendered}"
    );
    assert!(rendered.contains("--> milsi.yaml:2:"), "{rendered}");

    let dependencies_type = parse_config(
        "milsi.yaml",
        "project:\n  name: \"demo\"\n  version: \"0.1.0\"\n  edition: \"2026\"\ndependencies: []\n",
    )
    .unwrap_err();
    assert!(dependencies_type.message().contains("invalid milsi.yaml:"));
}

#[test]
fn validates_names_versions_and_editions() {
    assert!(validate_project_name("my_project").is_ok());
    assert!(validate_project_name("hello-world2").is_ok());
    assert!(validate_project_name("_private").is_ok());
    assert!(validate_project_name("").is_err());
    assert!(validate_project_name("1project").is_err());
    assert!(validate_project_name("bad name").is_err());

    for version in ["0.1.0", "1.2.3", "10.20.30-alpha.1", "1.0.0+build.5"] {
        assert!(validate_version(version).is_ok(), "{version}");
    }
    for version in ["1", "1.2", "01.2.3", "1.2.3.4", "1.2.x", "1.2.3-"] {
        assert!(validate_version(version).is_err(), "{version}");
    }

    assert!(validate_edition("2026").is_ok());
    assert!(validate_edition("2025").is_err());
}

#[test]
fn discovers_project_in_current_or_parent_directory() {
    let temp = TempDir::new("discover");
    let root = temp.path().join("hello");
    fs::create_dir_all(root.join("src").join("nested").join("deeper")).unwrap();
    fs::write(
        root.join("milsi.yaml"),
        VALID_CONFIG.replace("Milsi", "hello"),
    )
    .unwrap();
    fs::write(root.join("src").join("main.mls"), "print(\"hi\")\n").unwrap();

    let from_root = Project::discover(&root).unwrap();
    assert_eq!(from_root.name(), "hello");
    assert_eq!(from_root.config().project.edition, "2026");
    assert_eq!(from_root.root(), fs::canonicalize(&root).unwrap());
    assert!(from_root.entry_path().is_file());

    let from_nested = Project::discover(&root.join("src").join("nested").join("deeper")).unwrap();
    assert_eq!(from_nested.root(), from_root.root());
    assert_eq!(from_nested.manifest_path(), from_root.manifest_path());
}

#[test]
fn reports_missing_project_manifest() {
    let temp = TempDir::new("missing");
    let error = Project::discover(temp.path()).unwrap_err();
    assert!(matches!(error, ProjectError::NotFound { .. }), "{error:?}");
    let rendered = error.render();
    assert!(
        rendered.contains("error: could not find `milsi.yaml`"),
        "{rendered}"
    );
    assert!(error.help().unwrap().contains("milsi new"));
}

#[test]
fn creates_project_and_builds_a_checked_artifact() {
    let temp = TempDir::new("create");
    let destination = temp.path().join("starter");
    let created = create_project(&destination, "2026").unwrap();
    assert_eq!(created, destination);
    assert!(destination.join("milsi.yaml").is_file());
    assert!(destination.join("src").join("main.mls").is_file());
    assert!(destination.join(".gitignore").is_file());

    let project = Project::discover(&destination).unwrap();
    assert_eq!(project.name(), "starter");
    assert_eq!(project.version(), VERSION);
    assert_eq!(project.edition(), "2026");

    let source = SourceFile::new(
        "src/main.mls",
        fs::read_to_string(project.entry_path()).unwrap(),
    );
    compile(&source).unwrap();
    let artifact = build_project(&project, &source).unwrap();
    assert_eq!(
        artifact.relative_artifact,
        format!("target/milsi/starter-{VERSION}.mls")
    );
    assert_eq!(
        fs::read_to_string(&artifact.artifact_path).unwrap(),
        source.text()
    );
    let manifest = fs::read_to_string(&artifact.manifest_path).unwrap();
    assert!(manifest.contains("name: starter"), "{manifest}");
    assert!(manifest.contains("entry: src/main.mls"), "{manifest}");
    assert!(
        manifest.contains(&format!("artifact: starter-{VERSION}.mls")),
        "{manifest}"
    );

    let duplicate = create_project(&destination, "2026").unwrap_err();
    assert!(matches!(duplicate, ProjectError::AlreadyExists { .. }));
}
