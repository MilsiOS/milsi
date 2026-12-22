#[cfg(not(windows))]
mod unix;
#[cfg(windows)]
mod windows;

use std::path::{Path, PathBuf};

#[cfg(not(windows))]
use unix as platform;
#[cfg(windows)]
use windows as platform;

pub fn executable_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

pub fn default_install_dir() -> PathBuf {
    home_dir()
        .map(|home| home.join(crate::config::data::INSTALL_DIR).join("bin"))
        .unwrap_or_else(|| PathBuf::from(crate::config::data::INSTALL_DIR).join("bin"))
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

pub fn add_to_path(dir: &Path) -> std::io::Result<bool> {
    platform::add(dir)
}

pub fn remove_from_path(dir: &Path) -> std::io::Result<bool> {
    platform::remove(dir)
}
