mod replace;
#[cfg(test)]
mod tests;
mod version;

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde::Deserialize;

use crate::cli::arguments::SelfUpdateArgs;
use crate::config::data;
use crate::ui::output::Printer;

use replace::replace_executable;
use version::CURRENT_VERSION;

#[derive(Deserialize, Clone)]
struct ReleaseAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct GitHubRelease {
    tag_name: String,
    assets: Vec<ReleaseAsset>,
}

pub fn execute(arguments: SelfUpdateArgs) -> ExitCode {
    let printer = Printer::new();
    let target = current_target();
    let exe_ext = exe_extension();
    let expected_asset = format!("{}-{target}{exe_ext}", data::RELEASE_ASSET_PREFIX);

    let release = match fetch_latest_release() {
        Ok(release) => release,
        Err(error) => {
            printer.error(&format!("failed to fetch latest release: {error}"));
            printer.help("check your internet connection");
            return ExitCode::from(1);
        }
    };

    let latest_version = version::from_tag(&release.tag_name);

    if arguments.check {
        if latest_version == CURRENT_VERSION {
            printer.success(&format!(
                "{} v{CURRENT_VERSION}: you are up to date",
                data::NAME
            ));
        } else {
            printer.success(&format!(
                "{} v{CURRENT_VERSION}: a newer version is available (v{latest_version})",
                data::NAME
            ));
        }
        return ExitCode::SUCCESS;
    }

    if latest_version == CURRENT_VERSION {
        printer.success(&format!(
            "{} v{CURRENT_VERSION}: you already have the latest version",
            data::NAME
        ));
        return ExitCode::SUCCESS;
    }

    let asset = release
        .assets
        .iter()
        .find(|asset| asset.name == expected_asset)
        .cloned();

    let Some(asset) = asset else {
        printer.error(&format!(
            "no release asset found for {target} in release {}",
            release.tag_name
        ));
        printer.help(&format!(
            "expected asset `{expected_asset}` in the latest release"
        ));
        return ExitCode::from(1);
    };

    let current_exe = match env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            printer.error(&format!(
                "cannot determine current executable path: {error}"
            ));
            return ExitCode::from(1);
        }
    };

    printer.status(
        "Updating",
        &format!(
            "{} v{CURRENT_VERSION} -> v{latest_version} for {target}",
            data::NAME
        ),
    );
    printer.status("Downloading", &asset.browser_download_url);

    let response = match ureq::get(&asset.browser_download_url).call() {
        Ok(response) => response,
        Err(error) => {
            printer.error(&format!("failed to download update: {error}"));
            printer.help("check your internet connection");
            return ExitCode::from(1);
        }
    };

    if response.status() != 200 {
        printer.error(&format!("download returned status {}", response.status()));
        return ExitCode::from(1);
    }

    let mut reader = response.into_reader();
    let temp_path = match download_to_temp(&mut reader, &current_exe) {
        Ok(path) => path,
        Err(error) => {
            printer.error(&format!("failed to save downloaded update: {error}"));
            return ExitCode::from(1);
        }
    };

    if let Err(error) = replace_executable(&current_exe, &temp_path) {
        printer.error(&format!("failed to install update: {error}"));
        printer.help("run the installer with elevated privileges or close other milsi processes");
        let _ = fs::remove_file(&temp_path);
        return ExitCode::from(1);
    }

    printer.success(&format!(
        "{} updated to v{latest_version} successfully",
        data::NAME
    ));
    printer.dim(&format!(
        "   = help: run `{} --version` to verify",
        data::NAME
    ));
    ExitCode::SUCCESS
}

fn current_target() -> String {
    let os = match env::consts::OS {
        "windows" => "pc-windows-msvc",
        "linux" => "unknown-linux-gnu",
        _ => env::consts::OS,
    };
    format!("{}-{}", env::consts::ARCH, os)
}

fn exe_extension() -> &'static str {
    if env::consts::OS == "windows" {
        ".exe"
    } else {
        ""
    }
}

fn fetch_latest_release() -> io::Result<GitHubRelease> {
    let response = ureq::get(data::RELEASES_API)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", data::UPDATE_USER_AGENT)
        .call()
        .map_err(|error| io::Error::other(error.to_string()))?;

    if response.status() != 200 {
        return Err(io::Error::other(format!(
            "GitHub API returned status {}",
            response.status()
        )));
    }

    let mut reader = response.into_reader();
    let release: GitHubRelease = serde_json::from_reader(&mut reader)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error.to_string()))?;

    Ok(release)
}

fn download_to_temp(reader: &mut dyn Read, current_exe: &Path) -> io::Result<PathBuf> {
    let file_name = current_exe
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| data::NAME.to_string());
    let temp = current_exe.with_file_name(format!("{file_name}.new{}", exe_extension()));
    let mut file = fs::File::create(&temp)?;
    copy(reader, &mut file)?;
    file.sync_all()?;
    drop(file);
    Ok(temp)
}

fn copy(reader: &mut dyn Read, writer: &mut dyn Write) -> io::Result<u64> {
    let mut buffer = [0u8; 8192];
    let mut total = 0u64;
    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        writer.write_all(&buffer[..n])?;
        total += n as u64;
    }
    Ok(total)
}
