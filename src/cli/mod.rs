pub mod arguments;
mod commands;
pub mod status;

use std::process::ExitCode;

use clap::Parser;

use crate::console;

use arguments::{Cli, Command};

pub fn run() -> ExitCode {
    console::init();
    let cli = Cli::parse_from(command_line());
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
    if arguments.len() == 1 && arguments[0] == "-v" {
        arguments[0] = "--version".to_string();
    }
    arguments.insert(0, "milsi".to_string());
    arguments
}
