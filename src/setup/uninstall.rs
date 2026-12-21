use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::ExitCode;

use super::{paths, ui};

struct Removal {
    found_executable: bool,
    kept_folder: bool,
}

pub fn execute(install_dir: &Path) -> ExitCode {
    ui::info(&format!("removing milsi from {}", install_dir.display()));
    let removal = match remove_milsi_files(install_dir) {
        Ok(removal) => removal,
        Err(error) => {
            ui::error(&format!("cannot remove milsi: {error}"));
            return ExitCode::from(1);
        }
    };

    if !removal.found_executable {
        ui::warn("milsi is not installed in this folder");
    }
    if removal.kept_folder {
        ui::info("the folder and its PATH entry stay because it holds other files");
    } else {
        remove_path_entry(install_dir);
    }
    if removal.found_executable {
        ui::blank();
        ui::success("milsi removed");
    }
    ExitCode::SUCCESS
}

fn remove_milsi_files(install_dir: &Path) -> io::Result<Removal> {
    let executable = paths::executable_name("milsi");
    let found_executable = remove_file_if_present(&install_dir.join(&executable))?;
    for leftover in leftover_names(&executable) {
        remove_file_if_present(&install_dir.join(leftover))?;
    }
    Ok(Removal {
        found_executable,
        kept_folder: !remove_folder_if_empty(install_dir)?,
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

fn remove_folder_if_empty(folder: &Path) -> io::Result<bool> {
    match fs::read_dir(folder) {
        Ok(mut entries) => {
            if entries.next().is_some() {
                return Ok(false);
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(true),
        Err(error) => return Err(error),
    }
    fs::remove_dir(folder)?;
    Ok(true)
}

fn remove_path_entry(install_dir: &Path) {
    match paths::remove_from_path(install_dir) {
        Ok(true) => ui::info("PATH variable updated"),
        Ok(false) => {}
        Err(error) => ui::warn(&format!("cannot update the PATH variable: {error}")),
    }
}
