pub mod download;
pub mod paths;
pub mod ui;

use std::env;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use clap::Parser;

use crate::console;

#[derive(Debug, Parser)]
#[command(
    name = "milsi-setup",
    version,
    about = "Installer for the Milsi programming language",
    long_about = "Install the Milsi programming language and its command-line tool.\n\nRun it without arguments to get an interactive installer. The same file works as `milsi` when you rename it to `milsi.exe`."
)]
pub struct SetupCli {
    #[arg(short, long, help = "Use the default answers and ask no questions")]
    pub yes: bool,
    #[arg(long, value_name = "DIR", help = "Folder for the milsi executable")]
    pub dir: Option<PathBuf>,
    #[arg(
        long,
        value_name = "VERSION",
        help = "Milsi version to install (default: latest)"
    )]
    pub milsi_version: Option<String>,
    #[arg(long, help = "Do not add milsi to the PATH variable")]
    pub no_modify_path: bool,
    #[arg(
        long,
        help = "Install the copy inside this setup file and use no network"
    )]
    pub offline: bool,
    #[arg(long, help = "Remove milsi and its PATH entry from this computer")]
    pub uninstall: bool,
}

#[derive(Debug, Clone)]
pub struct Plan {
    pub install_dir: PathBuf,
    pub version: String,
    pub modify_path: bool,
}

impl Plan {
    fn from_cli(cli: &SetupCli) -> Self {
        let install_dir = cli
            .dir
            .clone()
            .or_else(|| env::var_os("MILSI_HOME").map(|home| PathBuf::from(home).join("bin")))
            .unwrap_or_else(paths::default_install_dir);
        let version = cli
            .milsi_version
            .clone()
            .or_else(|| env::var("MILSI_VERSION").ok())
            .unwrap_or_else(|| "latest".to_string());
        let modify_path = !cli.no_modify_path && env::var_os("MILSI_NO_MODIFY_PATH").is_none();
        Self {
            install_dir,
            version,
            modify_path,
        }
    }
}

pub fn main_entry() -> ExitCode {
    console::init();
    let cli = SetupCli::parse();
    run(cli)
}

pub fn run(cli: SetupCli) -> ExitCode {
    let mut plan = Plan::from_cli(&cli);

    if cli.uninstall {
        return uninstall(&plan);
    }

    if !cli.yes && std::io::stdin().is_terminal() {
        ui::banner();
        match ui::menu(&plan) {
            ui::Choice::Proceed => {}
            ui::Choice::Customize => plan = customize(plan),
            ui::Choice::Cancel => {
                ui::blank();
                ui::info("aborting installation");
                return ExitCode::SUCCESS;
            }
        }
    }

    match install(&plan, cli.offline) {
        Ok(version) => {
            report(&plan, &version);
            ExitCode::SUCCESS
        }
        Err(message) => {
            ui::error(&message);
            ExitCode::from(1)
        }
    }
}

fn customize(mut plan: Plan) -> Plan {
    ui::blank();
    let dir = ui::ask("Install folder", &plan.install_dir.display().to_string());
    plan.install_dir = PathBuf::from(dir);
    plan.version = ui::ask("Milsi version (latest or an exact version)", &plan.version);
    plan.modify_path = ui::confirm(
        &format!("Add {} to your PATH?", plan.install_dir.display()),
        plan.modify_path,
    );
    plan
}

fn install(plan: &Plan, offline: bool) -> Result<String, String> {
    let target = plan.install_dir.join(paths::executable_name("milsi"));
    std::fs::create_dir_all(&plan.install_dir).map_err(|error| {
        format!(
            "cannot create the install folder `{}`: {error}",
            plan.install_dir.display()
        )
    })?;

    if offline {
        ui::info("installing the copy inside this setup file");
        download::install_self(&target)
            .map_err(|error| format!("cannot copy the setup file: {error}"))?;
    } else {
        match download::fetch_release(&plan.version, &target) {
            Ok(()) => {}
            Err(error) => {
                ui::warn(&format!("download failed: {error}"));
                ui::warn("installing the copy inside this setup file instead");
                download::install_self(&target)
                    .map_err(|error| format!("cannot copy the setup file: {error}"))?;
            }
        }
    }

    ui::info(&format!(
        "installing milsi to {}",
        plan.install_dir.display()
    ));
    set_executable(&target).map_err(|error| format!("cannot finish the installation: {error}"))?;

    if plan.modify_path {
        match paths::add_to_path(&plan.install_dir) {
            Ok(true) => ui::info("PATH variable updated"),
            Ok(false) => ui::info("PATH variable already contains the install folder"),
            Err(error) => ui::warn(&format!("cannot update the PATH variable: {error}")),
        }
    }

    Ok(reported_version(&target))
}

#[cfg(unix)]
fn set_executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut permissions = std::fs::metadata(path)?.permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(path, permissions)
}

#[cfg(not(unix))]
fn set_executable(_path: &Path) -> std::io::Result<()> {
    Ok(())
}

fn reported_version(target: &Path) -> String {
    Command::new(target)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .filter(|text| !text.is_empty())
        .unwrap_or_else(|| "milsi (version not reported)".to_string())
}

fn report(plan: &Plan, version: &str) {
    ui::blank();
    ui::success("milsi installed");
    ui::blank();
    ui::success(&format!("version: {version}"));
    ui::success(&format!("location: {}", plan.install_dir.display()));
    ui::blank();
    println!("To get started, open a new terminal and run:");
    ui::blank();
    println!("  milsi --version");
    println!("  milsi new hello");
    println!("  cd hello");
    println!("  milsi run");
    ui::blank();
}

fn uninstall(plan: &Plan) -> ExitCode {
    ui::info(&format!("removing {}", plan.install_dir.display()));
    match std::fs::remove_dir_all(&plan.install_dir) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            ui::warn("milsi is not installed in this folder");
        }
        Err(error) => {
            ui::error(&format!("cannot remove the install folder: {error}"));
            return ExitCode::from(1);
        }
    }
    match paths::remove_from_path(&plan.install_dir) {
        Ok(true) => ui::info("PATH variable updated"),
        Ok(false) => {}
        Err(error) => ui::warn(&format!("cannot update the PATH variable: {error}")),
    }
    ui::blank();
    ui::success("milsi removed");
    ExitCode::SUCCESS
}
