//! `fylix.exe`. Everything is in the library (`fylix_app`, `lib.rs`); this only starts it, so
//! tests and benchmarks can use the same code.

// No console window in release builds; debug builds keep one for the log.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    fylix_app::run()
}
