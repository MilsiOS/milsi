use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::project::DEFAULT_EDITION;

#[derive(Debug, Parser)]
#[command(
    name = "milsi",
    version,
    about = "Toolchain for the Milsi programming language",
    long_about = "Create, check, build, run and update Milsi projects. Milsi source files use the .mls extension."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    #[command(name = "new", about = "Create a new Milsi project")]
    New(NewArgs),
    #[command(name = "run", about = "Compile and run the current Milsi project")]
    Run(RunArgs),
    #[command(
        name = "check",
        about = "Check the current Milsi project without running it"
    )]
    Check,
    #[command(
        name = "build",
        about = "Check the project and create a build artifact"
    )]
    Build,
    #[command(name = "self-update", about = "Update milsi to the latest version")]
    SelfUpdate(SelfUpdateArgs),
}

#[derive(Debug, Args)]
pub struct NewArgs {
    #[arg(help = "Directory to create for the new project")]
    pub path: PathBuf,
    #[arg(
        long,
        value_name = "EDITION",
        default_value = DEFAULT_EDITION,
        help = "Milsi language edition to use"
    )]
    pub edition: String,
}

#[derive(Debug, Args)]
pub struct RunArgs {
    #[arg(
        short,
        long,
        help = "Suppress CLI status messages and show only program output and errors"
    )]
    pub quiet: bool,
}

#[derive(Debug, Args)]
pub struct SelfUpdateArgs {
    #[arg(long, help = "Check for updates without downloading or installing")]
    pub check: bool,
}
