#[cfg(test)]
mod tests;

use std::ffi::c_void;
use std::io;
use std::os::windows::io::AsRawHandle;

const CP_UTF8: u32 = 65001;
const ENABLE_VIRTUAL_TERMINAL_PROCESSING: u32 = 0x0004;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn SetConsoleOutputCP(codepage: u32) -> i32;
    fn GetConsoleMode(console: *mut c_void, mode: *mut u32) -> i32;
    fn SetConsoleMode(console: *mut c_void, mode: u32) -> i32;
}

pub fn init() {
    unsafe {
        SetConsoleOutputCP(CP_UTF8);
    }
    enable_colors(io::stdout().as_raw_handle());
    enable_colors(io::stderr().as_raw_handle());
}

fn enable_colors(console: *mut c_void) {
    let mut mode = 0;
    unsafe {
        if GetConsoleMode(console, &mut mode) != 0 {
            SetConsoleMode(console, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
        }
    }
}
