use std::process::ExitCode;

fn main() -> ExitCode {
    milsi::console::init();
    milsi::cli::run()
}
