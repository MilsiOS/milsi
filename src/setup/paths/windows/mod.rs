#[cfg(test)]
mod tests;

use std::io;
use std::path::Path;

use windows_registry::{CURRENT_USER, Key, Type};

const ENVIRONMENT_KEY: &str = "Environment";
const PATH_VALUE: &str = "Path";

struct UserPath {
    text: String,
    expandable: bool,
}

pub fn add(dir: &Path) -> io::Result<bool> {
    add_to(ENVIRONMENT_KEY, dir)
}

pub fn remove(dir: &Path) -> io::Result<bool> {
    remove_from(ENVIRONMENT_KEY, dir)
}

fn add_to(key_path: &str, dir: &Path) -> io::Result<bool> {
    let key = CURRENT_USER.create(key_path)?;
    let current = read_user_path(&key)?;
    let target = dir.to_string_lossy().into_owned();
    if entries(&current.text).any(|entry| entry.eq_ignore_ascii_case(&target)) {
        return Ok(false);
    }
    let text = if current.text.trim_matches(';').is_empty() {
        target
    } else {
        format!("{};{target}", current.text.trim_end_matches(';'))
    };
    write_user_path(&key, &UserPath { text, ..current })?;
    Ok(true)
}

fn remove_from(key_path: &str, dir: &Path) -> io::Result<bool> {
    let key = CURRENT_USER.create(key_path)?;
    let current = read_user_path(&key)?;
    let target = dir.to_string_lossy();
    let kept: Vec<&str> = entries(&current.text)
        .filter(|entry| !entry.eq_ignore_ascii_case(&target))
        .collect();
    if kept.len() == entries(&current.text).count() {
        return Ok(false);
    }
    let text = kept.join(";");
    write_user_path(&key, &UserPath { text, ..current })?;
    Ok(true)
}

fn entries(text: &str) -> impl Iterator<Item = &str> {
    text.split(';')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
}

fn read_user_path(key: &Key) -> io::Result<UserPath> {
    let value = match key.get_value(PATH_VALUE).map_err(io::Error::from) {
        Ok(value) => value,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Ok(UserPath {
                text: String::new(),
                expandable: false,
            });
        }
        Err(error) => return Err(error),
    };
    Ok(UserPath {
        expandable: value.ty() == Type::ExpandString,
        text: String::try_from(value)?,
    })
}

fn write_user_path(key: &Key, path: &UserPath) -> io::Result<()> {
    if path.expandable || path.text.contains('%') {
        key.set_expand_string(PATH_VALUE, &path.text)?;
    } else {
        key.set_string(PATH_VALUE, &path.text)?;
    }
    Ok(())
}
