use std::time::Instant;

use crate::style::{self, DIM, GRAY, ORANGE};

pub fn start() -> Instant {
    Instant::now()
}

pub fn elapsed(started: Instant) -> String {
    format!("in {:.2}s", started.elapsed().as_secs_f64())
}

pub fn status(label: &str, message: &str) {
    let label = style::paint(&format!("{label:>12}"), ORANGE);
    eprintln!("{label} {}", style::paint(message, GRAY));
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
    eprintln!("{}", style::paint(&format!("note: {message}"), DIM));
}

pub fn generated(path: &str) {
    status("Generated", path);
}
