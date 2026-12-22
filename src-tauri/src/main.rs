// Without this, release builds on Windows would also open a console window
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tapewind_lib::run();
}
