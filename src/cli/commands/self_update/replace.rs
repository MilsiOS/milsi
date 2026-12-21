use std::env;
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

use super::exe_extension;

pub fn replace_executable(current_exe: &Path, temp_path: &Path) -> io::Result<()> {
    if env::consts::OS == "windows" {
        replace_executable_windows(current_exe, temp_path)
    } else {
        replace_executable_unix(current_exe, temp_path)
    }
}

fn replace_executable_windows(current_exe: &Path, temp_path: &Path) -> io::Result<()> {
    let file_name = current_exe
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| "milsi".to_string());
    let old_path = current_exe.with_file_name(format!("{file_name}.old{}", exe_extension()));

    fs::rename(current_exe, &old_path).or_else(|_| {
        Command::new("cmd")
            .args([
                "/C",
                "ren",
                current_exe.to_str().unwrap(),
                format!("{file_name}.old{}", exe_extension()).as_str(),
            ])
            .status()
            .map(|_| ())
            .map_err(io::Error::other)
    })?;

    fs::rename(temp_path, current_exe)?;

    let _ = fs::remove_file(&old_path);
    Ok(())
}

fn replace_executable_unix(current_exe: &Path, temp_path: &Path) -> io::Result<()> {
    let permissions = fs::metadata(current_exe)?.permissions();
    fs::set_permissions(temp_path, permissions)?;
    fs::rename(temp_path, current_exe)
}
