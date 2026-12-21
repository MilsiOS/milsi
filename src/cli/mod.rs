pub mod arguments;
mod commands;

use std::process::ExitCode;

use clap::Parser;

use arguments::{Cli, Command};

pub fn run() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::New(arguments) => commands::new(arguments),
        Command::Run(arguments) => commands::run(arguments),
        Command::Check => commands::check(),
        Command::Build => commands::build(),
        Command::SelfUpdate(arguments) => commands::self_update(arguments),
    }
}
