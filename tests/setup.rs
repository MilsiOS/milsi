mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use common::TempDir;

fn executable_name() -> String {
    format!("milsi{}", std::env::consts::EXE_SUFFIX)
}

fn uninstall_command(install_dir: &Path, profile: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_milsi-setup"));
    command
        .arg("--uninstall")
        .arg("--dir")
        .arg(install_dir)
        .env("MILSI_PROFILE", profile)
        .env("NO_COLOR", "1");
    command
}

fn uninstall(install_dir: &Path, profile: &Path) -> Output {
    uninstall_command(install_dir, profile)
        .output()
        .expect("milsi-setup binary must start")
}

fn stdout(output: &Output) -> String {
    assert!(
        output.status.success(),
        "uninstall failed with {:?}\nstderr:\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn uninstall_keeps_other_files_in_a_shared_folder() {
    let temp = TempDir::new("setup-shared");
    let shared = temp.path().join("bin");
    let nested = shared.join("tools");
    fs::create_dir_all(&nested).unwrap();
    fs::write(shared.join(executable_name()), "milsi").unwrap();
    fs::write(shared.join("other-tool"), "keep").unwrap();
    fs::write(nested.join("data.txt"), "keep").unwrap();

    let out = stdout(&uninstall(&shared, &temp.path().join("profile")));

    assert!(!shared.join(executable_name()).exists());
    assert!(shared.join("other-tool").is_file());
    assert!(nested.join("data.txt").is_file());
    assert!(out.contains("other files"), "{out}");
    assert!(out.contains("milsi removed"), "{out}");
}

#[test]
fn uninstall_removes_a_folder_that_only_holds_milsi_files() {
    let temp = TempDir::new("setup-dedicated");
    let dedicated = temp.path().join("bin");
    fs::create_dir_all(&dedicated).unwrap();
    let executable = executable_name();
    let suffix = std::env::consts::EXE_SUFFIX;
    fs::write(dedicated.join(&executable), "milsi").unwrap();
    fs::write(dedicated.join(format!("{executable}.part")), "partial").unwrap();
    fs::write(dedicated.join(format!("{executable}.new{suffix}")), "new").unwrap();
    if cfg!(windows) {
        fs::write(dedicated.join(format!("{executable}.old{suffix}")), "old").unwrap();
    }

    let out = stdout(&uninstall(&dedicated, &temp.path().join("profile")));

    assert!(!dedicated.exists());
    assert!(out.contains("milsi removed"), "{out}");
}

#[test]
fn uninstall_leaves_a_folder_without_milsi_untouched() {
    let temp = TempDir::new("setup-foreign");
    let foreign = temp.path().join("documents");
    fs::create_dir_all(&foreign).unwrap();
    fs::write(foreign.join("notes.txt"), "keep").unwrap();

    let out = stdout(&uninstall(&foreign, &temp.path().join("profile")));

    assert!(foreign.join("notes.txt").is_file());
    assert!(out.contains("milsi is not installed"), "{out}");
    assert!(!out.contains("milsi removed"), "{out}");
}

#[cfg(unix)]
#[test]
fn uninstall_drops_the_path_entry_only_with_the_folder() {
    let temp = TempDir::new("setup-path");
    let profile = temp.path().join("profile");
    let install_dir = temp.path().join("bin");
    let entry = format!("export PATH=\"{}:$PATH\"", install_dir.display());
    fs::create_dir_all(&install_dir).unwrap();
    fs::write(&profile, format!("\n# Milsi\n{entry}\n")).unwrap();
    fs::write(install_dir.join("milsi"), "milsi").unwrap();
    fs::write(install_dir.join("other-tool"), "keep").unwrap();

    stdout(&uninstall(&install_dir, &profile));
    assert!(fs::read_to_string(&profile).unwrap().contains(&entry));

    fs::remove_file(install_dir.join("other-tool")).unwrap();
    fs::write(install_dir.join("milsi"), "milsi").unwrap();
    stdout(&uninstall(&install_dir, &profile));
    assert!(!fs::read_to_string(&profile).unwrap().contains(&entry));
}

#[cfg(windows)]
#[test]
fn uninstall_succeeds_when_the_empty_folder_is_in_use() {
    let temp = TempDir::new("setup-busy");
    let install_dir = temp.path().join("bin");
    fs::create_dir_all(&install_dir).unwrap();
    fs::write(install_dir.join(executable_name()), "milsi").unwrap();

    let output = uninstall_command(&install_dir, &temp.path().join("profile"))
        .current_dir(&install_dir)
        .output()
        .expect("milsi-setup binary must start");
    let out = stdout(&output);

    assert!(!install_dir.join(executable_name()).exists());
    assert!(out.contains("cannot remove the empty folder"), "{out}");
    assert!(out.contains("milsi removed"), "{out}");
}

#[cfg(unix)]
#[test]
fn uninstall_through_a_symlink_still_drops_the_path_entry() {
    let temp = TempDir::new("setup-symlink");
    let profile = temp.path().join("profile");
    let target = temp.path().join("real");
    let link = temp.path().join("bin");
    let entry = format!("export PATH=\"{}:$PATH\"", link.display());
    fs::create_dir_all(&target).unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    fs::write(target.join("milsi"), "milsi").unwrap();
    fs::write(&profile, format!("\n# Milsi\n{entry}\n")).unwrap();

    let out = stdout(&uninstall(&link, &profile));

    assert!(!target.join("milsi").exists());
    assert!(!fs::read_to_string(&profile).unwrap().contains(&entry));
    assert!(out.contains("cannot remove the empty folder"), "{out}");
}
