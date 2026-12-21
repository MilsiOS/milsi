use std::path::{Path, PathBuf};

pub fn executable_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

pub fn default_install_dir() -> PathBuf {
    home_dir()
        .map(|home| home.join(".milsi").join("bin"))
        .unwrap_or_else(|| PathBuf::from(".milsi").join("bin"))
}

fn home_dir() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
}

#[cfg(not(windows))]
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

#[cfg(windows)]
mod platform {
    use std::io;
    use std::path::Path;
    use std::process::Command;

    const KEY: &str = "HKCU\\Environment";

    pub fn read_user_path() -> io::Result<String> {
        let output = Command::new("reg")
            .args(["query", KEY, "/v", "Path"])
            .output()?;
        if !output.status.success() {
            return Ok(String::new());
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix("Path") else {
                continue;
            };
            let Some(index) = rest.find("REG_") else {
                continue;
            };
            let after = &rest[index..];
            let value = after
                .find(char::is_whitespace)
                .map(|offset| &after[offset..])
                .unwrap_or("");
            return Ok(value.trim().to_string());
        }
        Ok(String::new())
    }

    pub fn write_user_path(value: &str) -> io::Result<()> {
        let kind = if value.contains('%') {
            "REG_EXPAND_SZ"
        } else {
            "REG_SZ"
        };
        let status = Command::new("reg")
            .args(["add", KEY, "/v", "Path", "/t", kind, "/d", value, "/f"])
            .output()?;
        if status.status.success() {
            Ok(())
        } else {
            Err(io::Error::other("`reg add` failed"))
        }
    }

    pub fn add(dir: &Path) -> io::Result<bool> {
        let current = read_user_path()?;
        let target = dir.to_string_lossy().into_owned();
        let entries = current
            .split(';')
            .map(str::trim)
            .filter(|entry| !entry.is_empty());
        if entries
            .into_iter()
            .any(|entry| entry.eq_ignore_ascii_case(&target))
        {
            return Ok(false);
        }
        let updated = if current.trim_matches(';').is_empty() {
            target
        } else {
            format!("{};{}", current.trim_end_matches(';'), target)
        };
        write_user_path(&updated)?;
        Ok(true)
    }

    pub fn remove(dir: &Path) -> io::Result<bool> {
        let current = read_user_path()?;
        let target = dir.to_string_lossy().into_owned();
        let entries: Vec<&str> = current
            .split(';')
            .map(str::trim)
            .filter(|entry| !entry.is_empty())
            .collect();
        let kept: Vec<&str> = entries
            .iter()
            .copied()
            .filter(|entry| !entry.eq_ignore_ascii_case(&target))
            .collect();
        if kept.len() == entries.len() {
            return Ok(false);
        }
        write_user_path(&kept.join(";"))?;
        Ok(true)
    }
}

#[cfg(not(windows))]
mod platform {
    use std::fs::{self, OpenOptions};
    use std::io::{self, Write};
    use std::path::Path;

    use super::profile_path;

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
}

pub fn add_to_path(dir: &Path) -> std::io::Result<bool> {
    platform::add(dir)
}

pub fn remove_from_path(dir: &Path) -> std::io::Result<bool> {
    platform::remove(dir)
}
