use std::io::{self, Write};

use crate::ui::colors;
use crate::ui::output::Printer;

use super::Plan;

const LOGO: &str = r"
  __  __ ___ _     ____ ___
 |  \/  |_ _| |   / ___|_ _|
 | |\/| || || |   \___ \| |
 | |  | || || |___ ___) | |
 |_|  |_|___|_____|____/___|
";

pub enum Choice {
    Proceed,
    Customize,
    Cancel,
}

pub fn blank() {
    println!();
}

pub fn info(message: &str) {
    Printer::new().info(message);
}

pub fn warn(message: &str) {
    let palette = colors::palette();
    println!("{} {}", palette.accent("warn:"), palette.text(message));
}

pub fn error(message: &str) {
    Printer::new().error(message);
}

pub fn success(message: &str) {
    Printer::new().success(message);
}

pub fn banner() {
    let printer = Printer::new();
    printer.accent(LOGO.trim_end());
    println!();
    printer.accent("Welcome to Milsi!");
    println!();
    printer.dim("This will download and install the Milsi programming language");
    printer.dim("and its command-line tool.");
    println!();
    printer.dim("You can uninstall at any time with `milsi-setup --uninstall`.");
}

pub fn options(plan: &Plan) {
    let palette = colors::palette();
    let path_state = if plan.modify_path { "yes" } else { "no" };
    println!();
    println!("{}", palette.text("Current installation options:"));
    println!();
    println!(
        "{}: {}",
        palette.dim(&format!("{:>26}", "install folder")),
        palette.text(&plan.install_dir.display().to_string())
    );
    println!(
        "{}: {}",
        palette.dim(&format!("{:>26}", "milsi version")),
        palette.text(&plan.version)
    );
    println!(
        "{}: {}",
        palette.dim(&format!("{:>26}", "modify PATH variable")),
        palette.text(path_state)
    );
    println!();
}

pub fn menu(plan: &Plan) -> Choice {
    let palette = colors::palette();
    println!();
    println!("{}", palette.text("Milsi will be installed in:"));
    println!();
    println!(
        "  {}",
        palette.accent(&plan.install_dir.display().to_string())
    );
    println!();
    println!(
        "{}",
        palette.dim("You can change this folder with the MILSI_HOME environment variable.")
    );
    println!();
    options(plan);
    loop {
        println!(
            "{} {}",
            palette.accent("1)"),
            palette.text("Proceed with standard installation (default - just press enter)")
        );
        println!(
            "{} {}",
            palette.accent("2)"),
            palette.text("Customize installation")
        );
        println!(
            "{} {}",
            palette.accent("3)"),
            palette.text("Cancel installation")
        );
        print!("{}", palette.bold("> "));
        let _ = io::stdout().flush();
        match read_line().as_str() {
            "" | "1" => return Choice::Proceed,
            "2" => return Choice::Customize,
            "3" => return Choice::Cancel,
            other => warn(&format!("`{other}` is not a choice; use 1, 2 or 3")),
        }
    }
}

pub fn ask(question: &str, default: &str) -> String {
    let palette = colors::palette();
    print!(
        "{} {}: ",
        palette.text(question),
        palette.dim(&format!("[{default}]"))
    );
    let _ = io::stdout().flush();
    let answer = read_line();
    if answer.is_empty() {
        default.to_string()
    } else {
        answer
    }
}

pub fn confirm(question: &str, default: bool) -> bool {
    let hint = if default { "Y/n" } else { "y/N" };
    let answer = ask(question, hint);
    if answer == hint {
        return default;
    }
    matches!(
        answer.to_ascii_lowercase().as_str(),
        "y" | "yes" | "true" | "1"
    )
}

pub fn read_line() -> String {
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return String::new();
    }
    while line.ends_with('\n') || line.ends_with('\r') {
        line.pop();
    }
    line.trim().to_string()
}
