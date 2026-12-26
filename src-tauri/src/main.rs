#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = fileforge_desktop::run() {
        eprintln!("FileForge startup failed: {error}");
        std::process::exit(1);
    }
}
