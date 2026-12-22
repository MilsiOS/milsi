use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::ExitCode;

use crate::config::data;

use super::{paths, ui};

struct Removal {
    found_executable: bool,
    holds_other_files: bool,
}

pub fn execute(install_dir: &Path) -> ExitCode {
    ui::info(&format!(
        "removing {} from {}",
        data::NAME,
        install_dir.display()
    ));
    let removal = match remove_milsi_files(install_dir) {
        Ok(removal) => removal,
        Err(error) => {
            ui::error(&format!("cannot remove {}: {error}", data::NAME));
            return ExitCode::from(1);
        }
    };

    if !removal.found_executable {
        ui::warn(&format!("{} is not installed in this folder", data::NAME));
    }
    if removal.holds_other_files {
        ui::info("the folder and its PATH entry stay because it holds other files");
    } else {
        remove_empty_folder(install_dir);
        remove_path_entry(install_dir);
    }
    if removal.found_executable {
        ui::blank();
        ui::success(&format!("{} removed", data::NAME));
    }
    ExitCode::SUCCESS
}

fn remove_milsi_files(install_dir: &Path) -> io::Result<Removal> {
    let executable = paths::executable_name(data::NAME);
    let found_executable = remove_file_if_present(&install_dir.join(&executable))?;
    for leftover in leftover_names(&executable) {
        remove_file_if_present(&install_dir.join(leftover))?;
    }
    Ok(Removal {
        found_executable,
        holds_other_files: holds_files(install_dir)?,
    })
}

fn leftover_names(executable: &str) -> Vec<String> {
    let mut names = vec![
        format!("{executable}.part"),
        paths::executable_name(&format!("{executable}.new")),
    ];
    if cfg!(windows) {
        names.push(paths::executable_name(&format!("{executable}.old")));
    }
    names
}

fn remove_file_if_present(path: &Path) -> io::Result<bool> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn holds_files(folder: &Path) -> io::Result<bool> {
    match fs::read_dir(folder) {
        Ok(mut entries) => Ok(entries.next().is_some()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn remove_empty_folder(folder: &Path) {
    match fs::remove_dir(folder) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => ui::warn(&format!("cannot remove the empty folder: {error}")),
    }
}

fn remove_path_entry(install_dir: &Path) {
    match paths::remove_from_path(install_dir) {
        Ok(true) => {
            super::environment::notify_changed();
            ui::info("PATH variable updated");
        }
        Ok(false) => {}
        Err(error) => ui::warn(&format!("cannot update the PATH variable: {error}")),
    }
}
