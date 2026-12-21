use std::io::{self, Write};

use super::Plan;

const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[1;32m";
const CYAN: &str = "\x1b[1;36m";
const YELLOW: &str = "\x1b[1;33m";
const RED: &str = "\x1b[1;31m";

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

fn paint(text: &str, color: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        text.to_string()
    } else {
        format!("{color}{text}{RESET}")
    }
}

pub fn blank() {
    println!();
}

pub fn info(message: &str) {
    println!("info: {message}");
}

pub fn warn(message: &str) {
    println!("{}", paint(&format!("warn: {message}"), YELLOW));
}

pub fn error(message: &str) {
    eprintln!("{}", paint(&format!("error: {message}"), RED));
}

pub fn success(message: &str) {
    println!("{}", paint(&format!("  {message}"), GREEN));
}

pub fn banner() {
    println!("{}", paint(LOGO.trim_end(), CYAN));
    println!();
    println!("{}", paint("Welcome to Milsi!", GREEN));
    println!();
    println!("This will download and install the Milsi programming language");
    println!("and its command-line tool.");
    println!();
    println!("You can uninstall at any time with `milsi-setup --uninstall`.");
}

pub fn options(plan: &Plan) {
    let path_state = if plan.modify_path { "yes" } else { "no" };
    println!();
    println!("Current installation options:");
    println!();
    println!("{:>26}: {}", "install folder", plan.install_dir.display());
    println!("{:>26}: {}", "milsi version", plan.version);
    println!("{:>26}: {}", "modify PATH variable", path_state);
    println!();
}

pub fn menu(plan: &Plan) -> Choice {
    println!();
    println!("Milsi will be installed in:");
    println!();
    println!("  {}", plan.install_dir.display());
    println!();
    println!("You can change this folder with the MILSI_HOME environment variable.");
    println!();
    options(plan);
    loop {
        println!("1) Proceed with standard installation (default - just press enter)");
        println!("2) Customize installation");
        println!("3) Cancel installation");
        print!("> ");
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
    print!("{question} [{default}]: ");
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
