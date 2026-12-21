use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use serde::Deserialize;

use crate::cli::arguments::SelfUpdateArgs;

const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const GITHUB_API_URL: &str = "https://api.github.com/repos/MilsiOS/milsi/releases/latest";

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
    let target = current_target();
    let exe_ext = exe_extension();
    let expected_asset = format!("milsi-{target}{exe_ext}");

    let release = match fetch_latest_release() {
        Ok(release) => release,
        Err(error) => {
            eprintln!("error: failed to fetch latest release: {error}");
            eprintln!("   = help: check your internet connection");
            return ExitCode::from(1);
        }
    };

    if arguments.check {
        if release.tag_name.as_str() == CURRENT_VERSION {
            println!("milsi v{CURRENT_VERSION}: you are up to date");
        } else {
            println!(
                "milsi v{CURRENT_VERSION}: a newer version is available ({})",
                release.tag_name
            );
        }
        return ExitCode::SUCCESS;
    }

    if release.tag_name.as_str() == CURRENT_VERSION {
        println!("milsi v{CURRENT_VERSION}: you already have the latest version");
        return ExitCode::SUCCESS;
    }

    let asset = release
        .assets
        .iter()
        .find(|a| a.name == expected_asset)
        .cloned();

    let Some(asset) = asset else {
        eprintln!(
            "error: no release asset found for {target} in release {}",
            release.tag_name
        );
        eprintln!("   = help: expected asset `{expected_asset}` in the latest release");
        return ExitCode::from(1);
    };

    let current_exe = match env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("error: cannot determine current executable path: {error}");
            return ExitCode::from(1);
        }
    };

    println!(
        "     Updating milsi v{} -> v{} for {}...",
        CURRENT_VERSION, release.tag_name, target
    );
    println!("     Downloading {}", asset.browser_download_url);

    let response = match ureq::get(&asset.browser_download_url).call() {
        Ok(response) => response,
        Err(error) => {
            eprintln!("error: failed to download update: {error}");
            eprintln!("   = help: check your internet connection");
            return ExitCode::from(1);
        }
    };

    if response.status() != 200 {
        eprintln!("error: download returned status {}", response.status());
        return ExitCode::from(1);
    }

    let mut reader = response.into_reader();
    let temp_path = download_to_temp(&mut reader, &current_exe);
    let temp_path = match temp_path {
        Ok(path) => path,
        Err(error) => {
            eprintln!("error: failed to save downloaded update: {error}");
            return ExitCode::from(1);
        }
    };

    if let Err(error) = replace_executable(&current_exe, &temp_path) {
        eprintln!("error: failed to install update: {error}");
        eprintln!(
            "   = help: run the installer with elevated privileges or close other milsi processes"
        );
        let _ = fs::remove_file(&temp_path);
        return ExitCode::from(1);
    }

    println!("     milsi updated to v{} successfully", release.tag_name);
    println!("   = help: run `milsi --version` to verify");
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
    let response = ureq::get(GITHUB_API_URL)
        .set("Accept", "application/vnd.github+json")
        .set("User-Agent", "milsi-self-update")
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
        .unwrap_or_else(|| "milsi".to_string());
    let temp = current_exe.with_file_name(format!("{file_name}.new{}", exe_extension()));
    let mut file = fs::File::create(&temp)?;
    copy(reader, &mut file)?;
    file.sync_all()?;
    drop(file);
    Ok(temp)
}

fn replace_executable(current_exe: &Path, temp_path: &Path) -> io::Result<()> {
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
    fs::rename(temp_path, current_exe)?;
    Ok(())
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
