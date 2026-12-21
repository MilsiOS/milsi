use std::env;
use std::time::Instant;

const GREEN: &str = "\x1b[1;32m";
const CYAN: &str = "\x1b[1;36m";
const RESET: &str = "\x1b[0m";

pub fn start() -> Instant {
    Instant::now()
}

pub fn elapsed(started: Instant) -> String {
    format!("in {:.2}s", started.elapsed().as_secs_f64())
}

pub fn status(label: &str, message: &str) {
    eprintln!("{}", paint(&format!("{:>12} {label}", message), GREEN));
}

pub fn note(message: &str) {
    eprintln!("{}", paint(&format!("note: {message}"), CYAN));
}

pub fn created(message: &str) {
    println!("{}", paint(&format!("{:>12} {message}", "Creating"), GREEN));
}

pub fn generated(path: &str) {
    eprintln!("{}", paint(&format!("{:>12} {path}", "Generated"), CYAN));
}

fn paint(text: &str, color: &str) -> String {
    if env::var_os("NO_COLOR").is_some() {
        text.to_string()
    } else {
        format!("{color}{text}{RESET}")
    }
}
