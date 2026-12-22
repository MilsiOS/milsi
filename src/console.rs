use crate::style;

pub fn init() {
    #[cfg(target_os = "windows")]
    {
        const CP_UTF8: u32 = 65001;
        unsafe extern "system" {
            fn SetConsoleOutputCP(codepage: u32) -> u32;
        }
        unsafe {
            SetConsoleOutputCP(CP_UTF8);
        }
    }
    style::init();
}
