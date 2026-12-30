#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
fn main() -> std::process::ExitCode {
    guardian::linux::run()
}

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    guardian::windows::run()
}
