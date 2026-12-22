use std::io::IsTerminal;
use std::sync::atomic::{AtomicBool, Ordering};

pub const ORANGE: &str = "\x1b[1;38;5;214m";
pub const GRAY: &str = "\x1b[38;5;250m";
pub const DIM: &str = "\x1b[38;5;244m";
pub const RED: &str = "\x1b[1;38;5;167m";

const RESET: &str = "\x1b[0m";

static ENABLED: AtomicBool = AtomicBool::new(false);

pub fn init() {
    ENABLED.store(allowed(), Ordering::Relaxed);
}

fn allowed() -> bool {
    if std::env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if std::env::var_os("CLICOLOR_FORCE").is_some_and(|value| value != "0") {
        return true;
    }
    if std::env::var_os("TERM").is_some_and(|value| value == "dumb") {
        return false;
    }
    std::io::stderr().is_terminal() || std::io::stdout().is_terminal()
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

pub fn paint(text: &str, color: &str) -> String {
    if enabled() {
        format!("{color}{text}{RESET}")
    } else {
        text.to_string()
    }
}
