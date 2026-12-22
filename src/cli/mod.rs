pub mod arguments;
mod commands;
pub mod status;

use std::process::ExitCode;

use clap::Parser;

use crate::config::data;
use crate::console;
use crate::version;

use arguments::{Cli, Command};

pub fn run() -> ExitCode {
    console::init();
    let arguments = command_line();
    if version_requested(&arguments) {
        version::print_version();
        return ExitCode::SUCCESS;
    }
    let cli = Cli::parse_from(arguments);
    match cli.command {
        Command::New(arguments) => commands::new(arguments),
        Command::Run(arguments) => commands::run(arguments),
        Command::Check(arguments) => commands::check(arguments),
        Command::Build => commands::build(),
        Command::Fmt => commands::fmt(),
        Command::Doc => commands::doc(),
        Command::Clean => commands::clean(),
        Command::SelfUpdate(arguments) => commands::self_update(arguments),
    }
}

fn command_line() -> Vec<String> {
    let mut arguments: Vec<String> = std::env::args().skip(1).collect();
    arguments.insert(0, data::NAME.to_string());
    arguments
}

fn version_requested(arguments: &[String]) -> bool {
    arguments.len() == 2 && matches!(arguments[1].as_str(), "-V" | "-v" | "--version")
}
