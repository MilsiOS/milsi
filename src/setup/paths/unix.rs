use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use super::home_dir;

pub fn add(dir: &Path) -> io::Result<bool> {
    let profile = profile_path();
    let line = format!("export PATH=\"{}:$PATH\"", dir.display());
    let existing = fs::read_to_string(&profile).unwrap_or_default();
    if existing.lines().any(|entry| entry.trim() == line) {
        return Ok(false);
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&profile)?;
    writeln!(file, "\n# Milsi\n{line}")?;
    Ok(true)
}

pub fn remove(dir: &Path) -> io::Result<bool> {
    let profile = profile_path();
    let line = format!("export PATH=\"{}:$PATH\"", dir.display());
    let Ok(existing) = fs::read_to_string(&profile) else {
        return Ok(false);
    };
    let kept: Vec<&str> = existing
        .lines()
        .filter(|entry| entry.trim() != line && entry.trim() != "# Milsi")
        .collect();
    if kept.len() == existing.lines().count() {
        return Ok(false);
    }
    let mut text = kept.join("\n");
    if existing.ends_with('\n') {
        text.push('\n');
    }
    fs::write(&profile, text)?;
    Ok(true)
}

fn profile_path() -> PathBuf {
    if let Some(path) = std::env::var_os("MILSI_PROFILE") {
        return PathBuf::from(path);
    }
    let home = home_dir().unwrap_or_else(|| PathBuf::from("."));
    let shell = std::env::var("SHELL").unwrap_or_default();
    if shell.ends_with("zsh") {
        home.join(".zshrc")
    } else if shell.ends_with("bash") {
        home.join(".bashrc")
    } else {
        home.join(".profile")
    }
}
