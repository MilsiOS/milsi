use std::path::Path;
use std::process::ExitCode;

fn invoked_as_language() -> bool {
    std::env::args_os()
        .next()
        .and_then(|argument| {
            Path::new(&argument)
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
        })
        .map(|stem| stem.eq_ignore_ascii_case(milsi::config::data::NAME))
        .unwrap_or(false)
}

fn main() -> ExitCode {
    if invoked_as_language() {
        return milsi::cli::run();
    }
    milsi::setup::main_entry()
}
