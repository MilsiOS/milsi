use std::ffi::c_void;
use std::fs::OpenOptions;
use std::os::windows::io::AsRawHandle;

use super::enable_colors;

const PROCESSED_AND_WRAPPED_OUTPUT: u32 = 0x0003;
const COLOR_OUTPUT: u32 = 0x0004;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn AllocConsole() -> i32;
    fn GetConsoleMode(console: *mut c_void, mode: *mut u32) -> i32;
    fn SetConsoleMode(console: *mut c_void, mode: u32) -> i32;
}

fn mode_of(console: *mut c_void) -> u32 {
    let mut mode = 0;
    assert_ne!(unsafe { GetConsoleMode(console, &mut mode) }, 0);
    mode
}

#[test]
fn colors_are_enabled_without_losing_other_console_modes() {
    unsafe { AllocConsole() };
    let screen = OpenOptions::new()
        .read(true)
        .write(true)
        .open("CONOUT$")
        .unwrap();
    let console = screen.as_raw_handle();
    let original = mode_of(console);
    assert_ne!(
        unsafe { SetConsoleMode(console, PROCESSED_AND_WRAPPED_OUTPUT) },
        0
    );

    enable_colors(console);

    let enabled = mode_of(console);
    unsafe { SetConsoleMode(console, original) };
    assert_eq!(enabled, PROCESSED_AND_WRAPPED_OUTPUT | COLOR_OUTPUT);
}
