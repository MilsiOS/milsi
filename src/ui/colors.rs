use std::env;
use std::io::IsTerminal;

pub const ORANGE: &str = "\x1b[1;38;5;214m";
pub const PLAIN: &str = "\x1b[38;5;250m";
pub const DIM: &str = "\x1b[38;5;244m";
pub const RED: &str = "\x1b[1;38;5;167m";
pub const BOLD: &str = "\x1b[1m";

const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    enabled: bool,
}

pub fn palette() -> Palette {
    Palette { enabled: allowed() }
}

fn allowed() -> bool {
    if env::var_os("NO_COLOR").is_some() {
        return false;
    }
    if env::var_os("CLICOLOR_FORCE").is_some_and(|value| value != "0") {
        return true;
    }
    if env::var_os("TERM").is_some_and(|value| value == "dumb") {
        return false;
    }
    std::io::stdout().is_terminal()
}

impl Palette {
    pub fn enabled(self) -> bool {
        self.enabled
    }

    pub fn accent(self, text: &str) -> String {
        self.paint(text, ORANGE)
    }

    pub fn text(self, text: &str) -> String {
        self.paint(text, PLAIN)
    }

    pub fn dim(self, text: &str) -> String {
        self.paint(text, DIM)
    }

    pub fn error(self, text: &str) -> String {
        self.paint(text, RED)
    }

    pub fn bold(self, text: &str) -> String {
        self.paint(text, BOLD)
    }

    fn paint(self, text: &str, color: &str) -> String {
        if self.enabled {
            format!("{color}{text}{RESET}")
        } else {
            text.to_string()
        }
    }
}
