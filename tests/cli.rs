mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use common::TempDir;
use milsi::config::data::VERSION;
use milsi::version::version_string;

fn milsi(current_dir: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_milsi"))
        .args(arguments)
        .current_dir(current_dir)
        .output()
        .expect("milsi binary must start")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn success(output: &Output) -> (String, String) {
    assert!(
        output.status.success(),
        "command failed with {:?}\nstdout:\n{}\nstderr:\n{}",
        output.status.code(),
        stdout(output),
        stderr(output)
    );
    (stdout(output), stderr(output))
}

#[test]
fn new_run_check_and_build_starter_project() {
    let temp = TempDir::new("cli-starter");

    let created = milsi(temp.path(), &["new", "hello"]);
    let (out, err) = success(&created);
    assert_eq!(out, "");
    assert!(
        err.contains("Creating binary (application) `hello` package"),
        "{err}"
    );

    let project_dir = temp.path().join("hello");
    assert!(project_dir.join("milsi.yaml").is_file());
    assert!(project_dir.join("src").join("main.mls").is_file());
    let manifest = fs::read_to_string(project_dir.join("milsi.yaml")).unwrap();
    assert!(manifest.contains("name: \"hello\""), "{manifest}");
    assert!(
        manifest.contains(&format!("version: \"{VERSION}\"")),
        "{manifest}"
    );
    assert!(manifest.contains("edition: \"2026\""), "{manifest}");
    assert!(manifest.contains("dependencies: {}"), "{manifest}");

    let (out, err) = success(&milsi(&project_dir, &["run"]));
    assert_eq!(out, "Hello, Milsi!\n");
    assert!(
        err.contains(&format!("Compiling hello v{VERSION} (")),
        "{err}"
    );
    assert!(
        err.contains("Finished `dev` profile [unoptimized + debuginfo] target(s) in "),
        "{err}"
    );
    assert!(err.contains("Running `src/main.mls`"), "{err}");

    let (out, err) = success(&milsi(&project_dir, &["run", "-q"]));
    assert_eq!(out, "Hello, Milsi!\n");
    assert_eq!(err, "");

    let nested = project_dir.join("src").join("deeper");
    fs::create_dir_all(&nested).unwrap();
    let (out, err) = success(&milsi(&nested, &["run", "-q"]));
    assert_eq!(out, "Hello, Milsi!\n");
    assert_eq!(err, "");

    let (out, err) = success(&milsi(&project_dir, &["check"]));
    assert_eq!(out, "");
    assert!(
        err.contains(&format!("Checking hello v{VERSION} (")),
        "{err}"
    );
    assert!(
        err.contains("Finished `dev` profile [unoptimized + debuginfo] target(s) in "),
        "{err}"
    );

    let (out, err) = success(&milsi(&project_dir, &["build"]));
    assert_eq!(out, "");
    assert!(
        err.contains(&format!("Compiling hello v{VERSION} (")),
        "{err}"
    );
    assert!(
        err.contains(&format!("artifact target/milsi/hello-{VERSION}.mls")),
        "{err}"
    );
    let artifact = project_dir
        .join("target")
        .join("milsi")
        .join(format!("hello-{VERSION}.mls"));
    let artifact_manifest = project_dir
        .join("target")
        .join("milsi")
        .join("manifest.yaml");
    assert!(artifact.is_file());
    assert!(artifact_manifest.is_file());
    assert_eq!(
        fs::read_to_string(&artifact).unwrap(),
        fs::read_to_string(project_dir.join("src").join("main.mls")).unwrap()
    );
    let artifact_manifest = fs::read_to_string(artifact_manifest).unwrap();
    assert!(
        artifact_manifest.contains("name: hello"),
        "{artifact_manifest}"
    );
    assert!(
        artifact_manifest.contains("entry: src/main.mls"),
        "{artifact_manifest}"
    );
}

#[test]
fn new_supports_editions_and_validates_destination() {
    let temp = TempDir::new("cli-new");

    let (_, _) = success(&milsi(temp.path(), &["new", "custom", "--edition", "2026"]));
    let manifest = fs::read_to_string(temp.path().join("custom").join("milsi.yaml")).unwrap();
    assert!(manifest.contains("edition: \"2026\""), "{manifest}");

    let unsupported = milsi(temp.path(), &["new", "future", "--edition", "2099"]);
    assert_eq!(unsupported.status.code(), Some(1));
    assert!(stderr(&unsupported).contains("unsupported edition `2099`"));
    assert!(stderr(&unsupported).contains("milsi new"));
    assert!(!temp.path().join("future").exists());

    let invalid_name = milsi(temp.path(), &["new", "1bad"]);
    assert_eq!(invalid_name.status.code(), Some(1));
    assert!(stderr(&invalid_name).contains("invalid project name `1bad`"));
    assert!(!temp.path().join("1bad").exists());

    let duplicate = milsi(temp.path(), &["new", "custom"]);
    assert_eq!(duplicate.status.code(), Some(1));
    assert!(stderr(&duplicate).contains("already exists"));
}

#[test]
fn check_rejects_errors_without_executing_program() {
    let temp = TempDir::new("cli-check-error");
    success(&milsi(temp.path(), &["new", "broken"]));
    let project = temp.path().join("broken");
    fs::write(
        project.join("src").join("main.mls"),
        "let value = 1\nvalue = 2\nprint(\"must not run\")\n",
    )
    .unwrap();

    let check = milsi(&project, &["check"]);
    assert_eq!(check.status.code(), Some(1));
    assert_eq!(stdout(&check), "");
    let err = stderr(&check);
    assert!(
        err.contains("error: cannot assign to immutable variable `value`"),
        "{err}"
    );
    assert!(err.contains("--> src/main.mls:2:1"), "{err}");
    assert!(err.contains("2 | value = 2"), "{err}");
    assert!(err.contains("variable is not declared as `mut`"), "{err}");
    assert!(
        err.contains("= help: declare it with `let mut value = ...`"),
        "{err}"
    );

    let run = milsi(&project, &["run"]);
    assert_eq!(run.status.code(), Some(1));
    assert_eq!(stdout(&run), "");
    let err = stderr(&run);
    assert!(
        err.contains("cannot assign to immutable variable `value`"),
        "{err}"
    );
    assert!(!err.contains("Running"), "{err}");

    let build = milsi(&project, &["build"]);
    assert_eq!(build.status.code(), Some(1));
    assert!(stderr(&build).contains("cannot assign to immutable variable `value`"));
    assert!(
        !project
            .join("target")
            .join("milsi")
            .join(format!("broken-{VERSION}.mls"))
            .exists()
    );
}

#[test]
fn run_reports_runtime_errors_and_quiet_mode_hides_status() {
    let temp = TempDir::new("cli-runtime-error");
    success(&milsi(temp.path(), &["new", "runtime"]));
    let project = temp.path().join("runtime");
    fs::write(
        project.join("src").join("main.mls"),
        "print(\"before\")\nprint(1 / 0)\nprint(\"after\")\n",
    )
    .unwrap();

    let quiet = milsi(&project, &["run", "-q"]);
    assert_eq!(quiet.status.code(), Some(1));
    assert_eq!(stdout(&quiet), "before\n");
    let err = stderr(&quiet);
    assert!(!err.contains("Running"), "{err}");
    assert!(err.contains("error: division by zero"), "{err}");
    assert!(err.contains("--> src/main.mls:2:7"), "{err}");
    assert!(err.contains("2 | print(1 / 0)"), "{err}");
    assert!(err.contains("the right operand is zero"), "{err}");
    assert!(!stdout(&quiet).contains("after"));

    let normal = milsi(&project, &["run"]);
    assert_eq!(normal.status.code(), Some(1));
    assert_eq!(stdout(&normal), "before\n");
    let err = stderr(&normal);
    assert!(err.contains("Running `src/main.mls`"), "{err}");
    assert!(err.contains("error: division by zero"), "{err}");

    let check = milsi(&project, &["check"]);
    success(&check);
}

#[test]
fn supports_top_level_and_main_programs_through_cli() {
    let temp = TempDir::new("cli-models");
    success(&milsi(temp.path(), &["new", "models"]));
    let project = temp.path().join("models");
    fs::write(
        project.join("src").join("main.mls"),
        "let name = \"Milsi\"\nprint(\"Hello \" + name)\n",
    )
    .unwrap();
    let (out, err) = success(&milsi(&project, &["run", "-q"]));
    assert_eq!(out, "Hello Milsi\n");
    assert_eq!(err, "");

    fs::write(
        project.join("src").join("main.mls"),
        "print(\"top\")\nfn main() {\n    print(\"main\")\n}\n",
    )
    .unwrap();
    let (out, _) = success(&milsi(&project, &["run", "-q"]));
    assert_eq!(out, "top\nmain\n");
}

#[test]
fn reports_missing_and_invalid_project_configuration() {
    let temp = TempDir::new("cli-config");

    let missing = milsi(temp.path(), &["run"]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(stdout(&missing).is_empty());
    let err = stderr(&missing);
    assert!(err.contains("error: could not find `milsi.yaml`"), "{err}");
    assert!(err.contains("= help:"), "{err}");

    let project = temp.path().join("bad_config");
    fs::create_dir_all(project.join("src")).unwrap();
    fs::write(
        project.join("milsi.yaml"),
        "project:\n  version: \"0.1.0\"\n  edition: \"2026\"\n\ndependencies: {}\n",
    )
    .unwrap();
    fs::write(project.join("src").join("main.mls"), "print(\"never\")\n").unwrap();

    let check = milsi(&project, &["check"]);
    assert_eq!(check.status.code(), Some(1));
    assert!(stdout(&check).is_empty());
    let err = stderr(&check);
    assert!(
        err.contains("error: missing required field `project.name` in milsi.yaml"),
        "{err}"
    );
    assert!(err.contains("--> milsi.yaml:"), "{err}");
    assert!(err.contains("= help:"), "{err}");
    assert!(!err.contains("Checking"), "{err}");

    fs::write(
        project.join("milsi.yaml"),
        "project:\n  name: \"bad_config\"\n  version: \"1.0\"\n  edition: \"2026\"\n",
    )
    .unwrap();
    let check = milsi(&project, &["check"]);
    assert_eq!(check.status.code(), Some(1));
    let err = stderr(&check);
    assert!(err.contains("invalid project version `1.0`"), "{err}");
    assert!(err.contains("--> milsi.yaml:3:3"), "{err}");

    fs::write(project.join("milsi.yaml"), "project: [broken\n").unwrap();
    let check = milsi(&project, &["check"]);
    assert_eq!(check.status.code(), Some(1));
    assert!(stderr(&check).contains("invalid milsi.yaml"));
}

#[test]
fn reports_missing_entry_file_and_uses_clear_usage_exit_codes() {
    let temp = TempDir::new("cli-entry");
    success(&milsi(temp.path(), &["new", "empty_project"]));
    let project = temp.path().join("empty_project");
    fs::remove_file(project.join("src").join("main.mls")).unwrap();

    let run = milsi(&project, &["run"]);
    assert_eq!(run.status.code(), Some(1));
    let err = stderr(&run);
    assert!(
        err.contains("failed to read entry file `src/main.mls`"),
        "{err}"
    );
    assert!(err.contains("must contain `src/main.mls`"), "{err}");

    let help = milsi(temp.path(), &["--help"]);
    let (out, _) = success(&help);
    assert!(out.contains("new"), "{out}");
    assert!(out.contains("run"), "{out}");
    assert!(out.contains("check"), "{out}");
    assert!(out.contains("build"), "{out}");

    let unknown = milsi(temp.path(), &["unknown-command"]);
    assert_eq!(unknown.status.code(), Some(2));
    assert!(
        stderr(&unknown).contains("unrecognized subcommand"),
        "{}",
        stderr(&unknown)
    );

    let missing_argument = milsi(temp.path(), &["new"]);
    assert_eq!(missing_argument.status.code(), Some(2));

    let version = milsi(temp.path(), &["--version"]);
    let (out, _) = success(&version);
    assert_eq!(out, format!("{}\n", version_string()));

    let short_version = milsi(temp.path(), &["-v"]);
    let (out, _) = success(&short_version);
    assert_eq!(out, format!("{}\n", version_string()));

    let upper_version = milsi(temp.path(), &["-V"]);
    let (out, _) = success(&upper_version);
    assert_eq!(out, format!("{}\n", version_string()));
}

#[test]
fn formats_documents_and_cleans_the_project() {
    let temp = TempDir::new("cli-tooling");
    success(&milsi(temp.path(), &["new", "tooling"]));
    let project = temp.path().join("tooling");
    fs::write(
        project.join("src").join("main.mls"),
        "fn main() {\nlet name=\"Milsi\"\nprint(\"Hello, {}!\",name)\n}\n",
    )
    .unwrap();

    let (_, err) = success(&milsi(&project, &["fmt"]));
    assert!(err.contains("Formatted src/main.mls"), "{err}");
    let formatted = fs::read_to_string(project.join("src").join("main.mls")).unwrap();
    assert!(formatted.contains("    let name"), "{formatted}");

    success(&milsi(&project, &["build"]));
    let (_, err) = success(&milsi(&project, &["doc"]));
    assert!(err.contains("target/doc/index.html"), "{err}");
    let document =
        fs::read_to_string(project.join("target").join("doc").join("index.html")).unwrap();
    assert!(document.contains("<code>main()</code>"), "{document}");

    let (_, err) = success(&milsi(&project, &["clean"]));
    assert!(err.contains("Removed target"), "{err}");
    assert!(!project.join("target").exists());

    let (out, _) = success(&milsi(&project, &["run", "-q"]));
    assert_eq!(out, "Hello, Milsi!\n");
}

#[test]
fn runs_and_checks_a_standalone_source_file() {
    let temp = TempDir::new("cli-file");
    let script = temp.path().join("script.mls");
    fs::write(&script, "print(\"from file\")\n").unwrap();

    let (out, err) = success(&milsi(temp.path(), &["run", "script.mls"]));
    assert_eq!(out, "from file\n");
    assert!(err.contains("Running `script.mls`"), "{err}");

    let (out, _) = success(&milsi(temp.path(), &["run", "-q", "script.mls"]));
    assert_eq!(out, "from file\n");

    let (_, err) = success(&milsi(temp.path(), &["check", "script.mls"]));
    assert!(err.contains("Checking script.mls ("), "{err}");

    let missing = milsi(temp.path(), &["run", "missing.mls"]);
    assert!(!missing.status.success());
    assert!(stderr(&missing).contains("failed to read `missing.mls`"));
}
