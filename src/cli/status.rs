use std::time::Instant;

use crate::ui::output::Printer;

pub fn start() -> Instant {
    Instant::now()
}

pub fn elapsed(started: Instant) -> String {
    format!("in {:.2}s", started.elapsed().as_secs_f64())
}

pub fn status(label: &str, message: &str) {
    Printer::new().status(label, message);
}

pub fn compiling(message: &str) {
    status("Compiling", message);
}

pub fn checking(message: &str) {
    status("Checking", message);
}

pub fn finished(started: Instant) {
    status(
        "Finished",
        &format!(
            "`dev` profile [unoptimized + debuginfo] target(s) {}",
            elapsed(started)
        ),
    );
}

pub fn running(target: &str) {
    status("Running", &format!("`{target}`"));
}

pub fn note(message: &str) {
    Printer::new().note(message);
}

pub fn generated(path: &str) {
    status("Generated", path);
}
