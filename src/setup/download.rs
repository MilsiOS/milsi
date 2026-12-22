use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

use serde::Deserialize;

use crate::config::data;
use crate::ui::output::Printer;

use super::paths;

pub use crate::config::data::REPOSITORY;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

pub fn base_url() -> String {
    env::var("MILSI_BASE_URL")
        .unwrap_or_else(|_| data::RELEASES_BASE_URL.to_string())
        .trim_end_matches('/')
        .to_string()
}

pub fn target_triplet() -> String {
    let os = match env::consts::OS {
        "windows" => "pc-windows-msvc",
        "linux" => "unknown-linux-gnu",
        other => other,
    };
    format!("{}-{}", env::consts::ARCH, os)
}

pub fn asset_name(triplet: &str) -> String {
    paths::executable_name(&format!("{}-{triplet}", data::RELEASE_ASSET_PREFIX))
}

fn asset_url(version: &str, triplet: &str) -> String {
    let asset = asset_name(triplet);
    if version == "latest" {
        return format!("{}/latest/download/{asset}", base_url());
    }
    let tag = if version.starts_with('v') {
        version.to_string()
    } else {
        format!("v{version}")
    };
    format!("{}/download/{tag}/{asset}", base_url())
}

fn latest_tag() -> io::Result<String> {
    let response = ureq::get(data::RELEASES_API)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", data::SETUP_USER_AGENT)
        .call()
        .map_err(|error| io::Error::other(error.to_string()))?;
    let release: Release = serde_json::from_reader(response.into_reader())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;
    Ok(release.tag_name)
}

pub fn fetch_release(version: &str, target: &Path) -> io::Result<()> {
    let triplet = target_triplet();
    let url = asset_url(version, &triplet);
    let tag = if version == "latest" {
        latest_tag().unwrap_or_else(|_| "latest".to_string())
    } else {
        version.to_string()
    };
    let printer = Printer::new();
    printer.info(&format!(
        "syncing channel updates for '{}-{tag}-{triplet}'",
        data::RELEASE_ASSET_PREFIX
    ));
    printer.info(&format!("downloading {url}"));

    let response = ureq::get(&url)
        .set("User-Agent", data::SETUP_USER_AGENT)
        .call()
        .map_err(|error| io::Error::other(error.to_string()))?;
    if response.status() != 200 {
        return Err(io::Error::other(format!(
            "the server returned status {}",
            response.status()
        )));
    }

    let total = response
        .header("Content-Length")
        .and_then(|value| value.parse::<u64>().ok());

    let partial = target.with_file_name(format!(
        "{}.part",
        target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| data::NAME.to_string())
    ));
    let mut file = fs::File::create(&partial)?;
    let mut reader = response.into_reader();
    let mut buffer = [0u8; 64 * 1024];
    let mut written = 0u64;
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        written += read as u64;
        show_progress(written, total);
    }
    finish_progress();
    file.sync_all()?;
    drop(file);

    if let Some(total) = total
        && written != total
    {
        let _ = fs::remove_file(&partial);
        return Err(io::Error::other(format!(
            "the download stopped early ({written} of {total} bytes)"
        )));
    }

    if target.exists() {
        let _ = fs::remove_file(target);
    }
    fs::rename(&partial, target)
}

pub fn install_self(target: &Path) -> io::Result<()> {
    let current = env::current_exe()?;
    if current == target {
        return Ok(());
    }
    fs::copy(&current, target)?;
    Ok(())
}

fn show_progress(written: u64, total: Option<u64>) {
    let percent = total.map(|total| {
        if total == 0 {
            100.0
        } else {
            (written as f64 / total as f64) * 100.0
        }
    });
    let message = match percent {
        Some(percent) => format!(
            "\r  downloading {:>3.0}% ({} / {})",
            percent,
            megabytes(written),
            megabytes(total.unwrap_or(0))
        ),
        None => format!("\r  downloading {}", megabytes(written)),
    };
    print!("{message}");
    let _ = io::stdout().flush();
}

fn finish_progress() {
    println!();
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}
