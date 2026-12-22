use crate::config::data;
use crate::ui::output::Printer;

pub fn version_string() -> String {
    format!(
        "{} {} ({} {})",
        data::NAME,
        data::VERSION,
        data::COMMIT,
        data::DATE
    )
}

pub fn print_version() {
    Printer::new().accent(&version_string());
}
