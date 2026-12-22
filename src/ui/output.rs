use super::colors::{self, Palette};

pub struct Printer {
    palette: Palette,
}

impl Printer {
    pub fn new() -> Self {
        Self {
            palette: colors::palette(),
        }
    }

    pub fn palette(&self) -> Palette {
        self.palette
    }

    pub fn accent(&self, text: &str) {
        println!("{}", self.palette.accent(text));
    }

    pub fn success(&self, text: &str) {
        println!("{}", self.palette.accent(&format!("  {text}")));
    }

    pub fn info(&self, text: &str) {
        println!(
            "{} {}",
            self.palette.accent("info:"),
            self.palette.text(text)
        );
    }

    pub fn warn(&self, text: &str) {
        eprintln!(
            "{} {}",
            self.palette.accent("warn:"),
            self.palette.text(text)
        );
    }

    pub fn error(&self, text: &str) {
        eprintln!(
            "{} {}",
            self.palette.error("error:"),
            self.palette.text(text)
        );
    }

    pub fn dim(&self, text: &str) {
        println!("{}", self.palette.dim(text));
    }

    pub fn bold(&self, text: &str) {
        println!("{}", self.palette.bold(text));
    }

    pub fn help(&self, text: &str) {
        eprintln!(
            "   {} {}",
            self.palette.accent("= help:"),
            self.palette.text(text)
        );
    }

    pub fn note(&self, text: &str) {
        eprintln!("{}", self.palette.dim(&format!("note: {text}")));
    }

    pub fn status(&self, label: &str, message: &str) {
        eprintln!(
            "{} {}",
            self.palette.accent(&format!("{label:>12}")),
            self.palette.text(message)
        );
    }
}

impl Default for Printer {
    fn default() -> Self {
        Self::new()
    }
}
