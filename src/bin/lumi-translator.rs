#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "../windows.rs"]
mod windows;

#[cfg(windows)]
fn main() {
    windows::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Windows x64 only. For Android build the lumi library with scripts/android.sh.");
    std::process::exit(1);
}
