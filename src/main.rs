use std::process::ExitCode;

#[cfg(target_os = "windows")]
fn init_console_utf8() {
    const CP_UTF8: u32 = 65001;
    unsafe extern "system" {
        fn SetConsoleOutputCP(codepage: u32) -> u32;
    }
    unsafe {
        SetConsoleOutputCP(CP_UTF8);
    }
}

#[cfg(not(target_os = "windows"))]
fn init_console_utf8() {}

fn main() -> ExitCode {
    init_console_utf8();
    milsi::cli::run()
}
